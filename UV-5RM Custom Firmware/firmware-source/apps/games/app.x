/* For the games in GAMES. The same as an app's own app.x, with the entry point first:
 * the firmware keeps calling the address where the loader's entry was, so a game that
 * the loader unpacks there has to start at the same place. */
MEMORY
{
  RAM : ORIGIN = 0x200001D0, LENGTH = 8192
}

ENTRY(app_entry);

SECTIONS
{
  .text : {
    KEEP(*(.text.app_entry))
    *(.text .text.*)
  } > RAM

  .rodata : {
    *(.rodata .rodata.*)
  } > RAM

  .data : {
    *(.data .data.*)
  } > RAM

  .bss (NOLOAD) : {
    *(.bss .bss.*)
    *(COMMON)
  } > RAM

  /DISCARD/ : {
    *(.ARM.exidx*)
    *(.ARM.extab*)
    *(.comment)
    *(.debug*)
    *(.eh_frame*)
  }
}

ASSERT((app_entry & ~1) == ORIGIN(RAM), "app_entry must come first")
