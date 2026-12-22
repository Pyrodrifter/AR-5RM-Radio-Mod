/* AT32F421C8T7: 64K flash total, split by the stock KDH_Bootloader into
 * a 4K bootloader region (0x08000000-0x08001000, left untouched) and a
 * 60K application region starting at 0x080010000
 */
MEMORY
{
  FLASH : ORIGIN = 0x08001000, LENGTH = 60K
  RAM   : ORIGIN = 0x20000000, LENGTH = 16K
}

/* Apps are linked for an arena at 0x200001D0 (their app.x), and nothing
 * relocates them. If the firmware's statics push it anywhere else, every app
 * crashes, so stop the build instead. */
ASSERT(__suninit == 0x200001D0, "The app arena moved: the firmware's statics must end in 0x200001C1..0x200001D0")
