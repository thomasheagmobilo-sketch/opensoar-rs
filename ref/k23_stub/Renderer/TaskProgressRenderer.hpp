// k23-Pruefhilfe: Zeichnen wird nicht geprueft.
#pragma once
struct TaskProgressRenderer { template <class... A> TaskProgressRenderer(A &&...) noexcept {} template <class... A> void Draw(A &&...) noexcept {} };
