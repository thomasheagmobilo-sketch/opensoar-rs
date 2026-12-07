// k3-Pruefhilfe: Logger-Attrappe (Replay ruft nur ClearBuffer).
#pragma once
class Logger {
public:
  int cleared = 0;
  void ClearBuffer() noexcept { ++cleared; }
};
