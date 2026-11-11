# The one entry point every intercepted FMOD function jumps to (x86-64 System V). A generated stub loads the function's table
# index into r11d and jumps here. We save the argument registers and the first stack words into a frame, let C log and resolve the
# real function, call it with exactly the same arguments, hand the result to C, and return it. Written for this tool; no FMOD code.
#
# Frame layout (must match struct pzr_frame in trace_shim.c): gp[6] at 0, xmm[8] at 48, stack words [12] at 112, result 208,
# index 216, real function 224, entry time 232; 240 bytes in all.

        .text
        .globl  pzr_common
        .hidden pzr_common
        .type   pzr_common, @function
pzr_common:
        pushq   %rbp
        movq    %rsp, %rbp
        subq    $240, %rsp
        movq    %rdi, 0(%rsp)
        movq    %rsi, 8(%rsp)
        movq    %rdx, 16(%rsp)
        movq    %rcx, 24(%rsp)
        movq    %r8, 32(%rsp)
        movq    %r9, 40(%rsp)
        movsd   %xmm0, 48(%rsp)
        movsd   %xmm1, 56(%rsp)
        movsd   %xmm2, 64(%rsp)
        movsd   %xmm3, 72(%rsp)
        movsd   %xmm4, 80(%rsp)
        movsd   %xmm5, 88(%rsp)
        movsd   %xmm6, 96(%rsp)
        movsd   %xmm7, 104(%rsp)
        movl    %r11d, %eax
        movq    %rax, 216(%rsp)
        .set    i, 0
        .rept   12
        movq    (16 + 8 * i)(%rbp), %rax
        movq    %rax, (112 + 8 * i)(%rsp)
        .set    i, i + 1
        .endr
        movq    %rsp, %rdi
        call    pzr_before
        movq    %rax, 224(%rsp)
        movq    0(%rsp), %rdi
        movq    8(%rsp), %rsi
        movq    16(%rsp), %rdx
        movq    24(%rsp), %rcx
        movq    32(%rsp), %r8
        movq    40(%rsp), %r9
        movsd   48(%rsp), %xmm0
        movsd   56(%rsp), %xmm1
        movsd   64(%rsp), %xmm2
        movsd   72(%rsp), %xmm3
        movsd   80(%rsp), %xmm4
        movsd   88(%rsp), %xmm5
        movsd   96(%rsp), %xmm6
        movsd   104(%rsp), %xmm7
        subq    $96, %rsp
        .set    i, 0
        .rept   12
        movq    (96 + 112 + 8 * i)(%rsp), %rax
        movq    %rax, (8 * i)(%rsp)
        .set    i, i + 1
        .endr
        movq    (96 + 224)(%rsp), %r11
        movl    $8, %eax
        call    *%r11
        addq    $96, %rsp
        movq    %rax, 208(%rsp)
        movq    %rsp, %rdi
        call    pzr_after
        movq    208(%rsp), %rax
        leave
        ret
        .size   pzr_common, .-pzr_common
        .section .note.GNU-stack,"",@progbits
