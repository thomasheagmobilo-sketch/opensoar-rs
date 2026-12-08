// k25-Pruefhilfe: nur der Aufrufweg GetOrderedTask().GetTaskAdvance().GetState()
#pragma once
class TaskAdvance { public: enum State { MANUAL = 0, AUTO, START_ARMED, START_DISARMED, TURN_ARMED, TURN_DISARMED }; State state = MANUAL; State GetState() const noexcept { return state; } };
class OrderedTask { public: TaskAdvance advance; const TaskAdvance &GetTaskAdvance() const noexcept { return advance; } };
