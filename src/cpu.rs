#[derive(Debug)]
pub struct Cpu {
    pub registers: [u32; 32],
    pub pc: u32,
}
impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: [0; 32],
            pc: 0,
        }
    }

    pub fn execute(&mut self, instruction: u32, ram: &mut [u8]) -> Result<(), &'static str> {
        let opcode = instruction & 0x7f;
        let funct3 = (instruction >> 12) & 0x7;
        let rs2 = ((instruction >> 20) & 0x1f) as usize;
        let funct7 = instruction >> 25;
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let imm = (instruction as i32) >> 20;

        if opcode == 0x63 {
            return self.execute_branch(instruction, funct3, rs1, rs2);
        }

        if opcode == 0x6f {
            let offset = Self::decode_jal_offset(instruction);
            let target = self.pc.wrapping_add(offset as u32);
            return self.jump(rd, target);
        }

        if opcode == 0x67 && funct3 == 0 {
            let target = self.registers[rs1].wrapping_add(imm as u32) & !1;
            return self.jump(rd, target);
        }

        // sw lw

        if opcode == 0x23 && funct3 == 0x2 {
            let bits = (funct7 << 5) | rd as u32;
            let offset = ((bits << 20) as i32) >> 20;
            let address = self.registers[rs1].wrapping_add(offset as u32);
            let range = Self::word_range(address, ram.len())?;

            ram[range].copy_from_slice(&self.registers[rs2].to_le_bytes());
            self.pc = self.pc.wrapping_add(4);
            return Ok(());
        }

        let value = match (opcode, funct3, funct7) {
            (0x13, 0, _) => self.registers[rs1].wrapping_add(imm as u32),
            (0x33, 0, 0) => self.registers[rs1].wrapping_add(self.registers[rs2]),
            (0x33, 0, 0x20) => self.registers[rs1].wrapping_sub(self.registers[rs2]),
            (0x33, 0x4, 0) => self.registers[rs1] ^ self.registers[rs2],
            (0x33, 0x7, 0) => self.registers[rs1] & self.registers[rs2],
            (0x03, 0x2, _) => {
                let address = self.registers[rs1].wrapping_add(imm as u32);
                let range = Self::word_range(address, ram.len())?;
                let bytes = &ram[range];

                u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
            }
            _ => return Err("Not have done that yet bruh"),
        };

        if rd != 0 {
            self.registers[rd] = value;
        }

        self.pc = self.pc.wrapping_add(4);
        Ok(())
    }

    fn decode_jal_offset(instruction: u32) -> i32 {
        let bits = ((instruction >> 31) << 20)
            | (((instruction >> 12) & 0xff) << 12)
            | (((instruction >> 20) & 1) << 11)
            | (((instruction >> 21) & 0x3ff) << 1);

        ((bits << 11) as i32) >> 11
    }

    fn jump(&mut self, rd: usize, target: u32) -> Result<(), &'static str> {
        if target % 4 != 0 {
            return Err("Unaligned jump target");
        }

        if rd != 0 {
            self.registers[rd] = self.pc.wrapping_add(4);
        }

        self.pc = target;
        Ok(())
    }

    fn execute_branch(
        &mut self,
        instruction: u32,
        funct3: u32,
        rs1: usize,
        rs2: usize,
    ) -> Result<(), &'static str> {
        let left = self.registers[rs1];
        let right = self.registers[rs2];

        let taken = match funct3 {
            0x0 => left == right,                   // BEQ
            0x1 => left != right,                   // BNE
            0x4 => (left as i32) < (right as i32),  // BLT
            0x5 => (left as i32) >= (right as i32), // BGE
            0x6 => left < right,                    // BLTU
            0x7 => left >= right,                   // BGEU
            _ => return Err("Unsupported branch my bad send pr"),
        };

        let next_pc = if taken {
            let offset = Self::decode_branch_offset(instruction);
            let target = self.pc.wrapping_add(offset as u32);
            if target % 4 != 0 {
                return Err("Inaligned branch target");
            }

            target
        } else {
            self.pc.wrapping_add(4)
        };

        self.pc = next_pc;
        Ok(())
    }

    pub fn step(&mut self, program: &[u32], ram: &mut [u8]) -> Result<(), &'static str> {
        let index = (self.pc / 4) as usize;
        let instruction = *program.get(index).ok_or("PC is outside of program")?;
        self.execute(instruction, ram)
    }

    fn decode_branch_offset(instruction: u32) -> i32 {
        let bits = ((instruction >> 31) << 12)
            | (((instruction >> 7) & 0x1) << 11)
            | (((instruction >> 25) & 0x3f) << 5)
            | (((instruction >> 8) & 0xf) << 1);

        ((bits << 19) as i32) >> 19
    }

    fn word_range(address: u32, ram_len: usize) -> Result<std::ops::Range<usize>, &'static str> {
        if address % 4 != 0 {
            return Err("Unaligned word adress");
        }

        let start = usize::try_from(address).map_err(|_| "Address outside of ram")?;
        let end = start.checked_add(4).ok_or("Address outside of ram")?;

        if end > ram_len {
            return Err("Address os ouside of ram");
        }

        Ok(start..end)
    }
}
