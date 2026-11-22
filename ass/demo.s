.section .text
.globl _start

_start:
    addi x1, x0, 42
    addi x2, x1, -1
    add  x3, x1, x2
