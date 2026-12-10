// k11-Pruefhilfe: Logger-Attrappe; LogStartEvent/LogPoint werden als Ereignis aufgezeichnet (Zahlencodes 20/21).
#pragma once
struct NMEAInfo;
extern void k11_event(long long code);
class Logger {
public:
  void LogPoint(const NMEAInfo &) { k11_event(21); }
  void LogStartEvent(const NMEAInfo &) { k11_event(20); }
};
