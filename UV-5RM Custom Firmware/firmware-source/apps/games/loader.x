/* The loader is stored in one piece. Its entry copies `.body` to the top of the arena and
 * goes on there, so that a game can be unpacked below it. */
ARENA = 0x200001D0;
ARENA_END = ARENA + 8192;

ENTRY(app_entry);

SECTIONS
{
  .entry ARENA : {
    KEEP(*(.entry))
    . = ALIGN(4);
  }
  __body_from = ADDR(.entry) + SIZEOF(.entry);

  .body (ARENA_END - 440) : AT(__body_from) {
    __body = .;
    *(.text .text.*)
    *(.rodata .rodata.*)
    *(.data .data.*)
    . = ALIGN(4);
    __body_end = .;
  }

  .bss (NOLOAD) : {
    *(.bss .bss.*)
    *(COMMON)
  }

  /DISCARD/ : {
    *(.ARM.exidx*)
    *(.ARM.extab*)
    *(.comment)
    *(.debug*)
    *(.eh_frame*)
  }
}

ASSERT(__body_end <= ARENA_END, "The loader is too big for the top of the arena")
ASSERT(SIZEOF(.bss) == 0, "The loader can't have statics that start at zero")
