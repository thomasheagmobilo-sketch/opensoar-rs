// k25-Pruefhilfe: Logger nur mit IsLoggerActive
#pragma once
class Logger { public: bool active = false; bool IsLoggerActive() const noexcept { return active; } };
