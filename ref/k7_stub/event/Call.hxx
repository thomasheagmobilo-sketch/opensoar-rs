#pragma once
#include "event/SocketEvent.hxx"
template<typename F> void BlockingCall(EventLoop &, F &&f) { f(); }
