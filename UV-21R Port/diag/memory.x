/* Same app slot as the real firmware: KDH bootloader owns the first 4K. */
MEMORY
{
  FLASH : ORIGIN = 0x08001000, LENGTH = 60K
  RAM   : ORIGIN = 0x20000000, LENGTH = 8K
}
