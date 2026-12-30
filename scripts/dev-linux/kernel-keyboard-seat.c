/* Preloaded into vimcord-check's headless sway when it types with a kernel
 * keyboard (kernel-keyboard.py): of all input devices on the machine, sway
 * may open that keyboard and no other, and holds it grabbed (EVIOCGRAB), so
 * its keys reach nothing but this sway.
 *
 * sway opens devices through libseat. The check starts it with a
 * LIBSEAT_BACKEND that does not exist, and only this file turns on the one
 * that opens devices without a login session (noop): when the preload does
 * not take (a sway with a file capability ignores LD_PRELOAD), sway gets no
 * seat and ends, with no device opened (task T156).
 *
 * KERNEL_KEYBOARD_NODE is the keyboard's device node, KERNEL_KEYBOARD_PHYS
 * its phys string, new for each check. With VIMCORD_CHECK_TOUCHPAD=1 the
 * check's touchpad (kernel-touchpad.py) is let in the same way, by
 * KERNEL_TOUCHPAD_NODE and KERNEL_TOUCHPAD_PHYS. Each open is told on stderr, sway's
 * log.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <linux/input.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>

struct libseat;

__attribute__((constructor)) static void kernel_keyboard_start(void) {
   setenv("LIBSEAT_BACKEND", "noop", 1);
   /* Not for the programs sway starts. */
   unsetenv("LD_PRELOAD");
}

int libseat_open_device(struct libseat *seat, const char *path, int *fd) {
   int (*open_device)(struct libseat *, const char *, int *) =
      (int (*)(struct libseat *, const char *, int *))dlsym(RTLD_NEXT, "libseat_open_device");
   int (*close_device)(struct libseat *, int) =
      (int (*)(struct libseat *, int))dlsym(RTLD_NEXT, "libseat_close_device");
   const char *node = getenv("KERNEL_KEYBOARD_NODE");
   const char *phys = getenv("KERNEL_KEYBOARD_PHYS");
   const char *touchpad = getenv("KERNEL_TOUCHPAD_NODE");
   char got[128] = "";

   if (touchpad && strcmp(path, touchpad) == 0) {
      node = touchpad;
      phys = getenv("KERNEL_TOUCHPAD_PHYS");
   }
   if (!open_device || !close_device || !node || !phys || !*phys || strcmp(path, node) != 0) {
      fprintf(stderr, "kernel-keyboard-seat: refused %s\n", path);
      errno = EACCES;
      return -1;
   }
   int device = open_device(seat, path, fd);
   if (device < 0) {
      fprintf(stderr, "kernel-keyboard-seat: could not open %s: %s\n", path, strerror(errno));
      return -1;
   }
   /* The node's number may have gone to another device meanwhile. */
   if (ioctl(*fd, EVIOCGPHYS(sizeof(got) - 1), got) < 0 || strcmp(got, phys) != 0
       || ioctl(*fd, EVIOCGRAB, 1) < 0) {
      fprintf(stderr, "kernel-keyboard-seat: closed %s: not the check's device, or no grab\n", path);
      close_device(seat, device);
      *fd = -1;
      errno = EACCES;
      return -1;
   }
   fprintf(stderr, "kernel-keyboard-seat: opened and grabbed %s\n", path);
   return device;
}
