.section .text
.globl _start

_start:
    addi x1, x0, 5      # Counter
    addi x2, x0, 0      # Running sum

.Lloop:
    add  x2, x2, x1
    addi x1, x1, -1
    bne  x1, x0, .Lloop
