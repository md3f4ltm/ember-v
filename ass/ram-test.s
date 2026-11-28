.section .text
.global _start

_start:
        addi x1, x0, 64
        addi x2, x0, 42
        sw   x2, -4(x1)
        lw   x3, -4(x1)
