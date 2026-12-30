// Runs sunhook's own common/sh_fixup.c (compiled beside this) with one thread
// that is late in the first round, as on a starved machine. The thread blocks
// SIGRTMAX until the second round has sent its signals, so two are queued.
// late.sh builds it. ./late [late|ontime] [handler]: "handler" sets a no-op
// SIGRTMAX handler before the first round.
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include "sh_fixup.h"
#include "sh_log.h"

sh_log_prio_t sh_log_priority = SH_LOG_PRIO_SILENT;
void sh_log_print(sh_log_prio_t prio, const char *fmt, ...) { (void)prio; (void)fmt; }
int sh_safe_pthread_mutex_lock(pthread_mutex_t *m) { return pthread_mutex_lock(m); }
int sh_safe_pthread_mutex_unlock(pthread_mutex_t *m) { return pthread_mutex_unlock(m); }

static atomic_int ready, second;

static void nothing(int signum) { (void)signum; }

static void *thread(void *late) {
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGRTMAX);
  if (late) pthread_sigmask(SIG_BLOCK, &set, NULL);
  ready = 1;
  while (!second) usleep(100);
  usleep(10000);  // the second round has sent its signal by now
  if (late) pthread_sigmask(SIG_UNBLOCK, &set, NULL);
  for (;;) pause();
}

int main(int argc, char **argv) {
  int late = argc > 1 && !strcmp(argv[1], "late");
  if (argc > 2) signal(SIGRTMAX, nothing);
  pthread_t t;
  pthread_create(&t, NULL, thread, late ? &late : NULL);
  while (!ready) usleep(100);
  sh_fixup_stop();
  sh_fixup_resume(NULL, NULL, 0);
  second = 1;
  sh_fixup_stop();
  sh_fixup_resume(NULL, NULL, 0);
  usleep(100000);
  puts("survived");
}
