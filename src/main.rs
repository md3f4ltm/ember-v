mod cpu;
use cpu::Cpu;
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ram = [0u8; 256];

    let path = env::args_os()
        .nth(1)
        .ok_or("Usage: ember-v <program.bin?")?;
    let bytes = fs::read(path)?;

    if bytes.is_empty() || bytes.len() % 4 != 0 {
        return Err("Expected a non empty file of 4-byte RV32I instructions".into());
    }

    let end_pc = u32::try_from(bytes.len())?;

    let program: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();

    let mut cpu = Cpu::new();

    loop {
        if end_pc == cpu.pc {
            break;
        }
        cpu.step(&program, &mut ram)?;
        println!("x1 = {:?}, pc = {}", cpu.registers, cpu.pc);
    }

    Ok(())
}
