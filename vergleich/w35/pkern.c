// w35: Programm starten und Befehle/Takte getrennt fuer Leistungskerne melden (macOS, proc_pid_rusage V6).
// Aufruf: pkern <programm> < eingabe > ausgabe ; stderr: instr takte p_instr p_takte
#include <libproc.h>
#include <spawn.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
extern char **environ;
int main(int argc, char **argv) {
  pid_t p;
  siginfo_t s;
  struct rusage_info_v6 r;
  if (argc < 2 || posix_spawn(&p, argv[1], 0, 0, argv + 1, environ)) return 2;
  if (waitid(P_PID, p, &s, WEXITED | WNOWAIT)) return 3;
  if (proc_pid_rusage(p, RUSAGE_INFO_V6, (rusage_info_t *)&r)) return 4;
  waitpid(p, 0, 0);
  fprintf(stderr, "%llu %llu %llu %llu\n", r.ri_instructions, r.ri_cycles, r.ri_pinstructions, r.ri_pcycles);
  return s.si_status;
}
