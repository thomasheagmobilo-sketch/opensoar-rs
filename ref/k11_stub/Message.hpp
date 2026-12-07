// k11-Pruefhilfe: Message::AddMessage heisst hier K11AddMessage (ref/stubs.o bringt schon ein AddMessage mit; ein zweites
// wuerde doppelt gelinkt). Das Makro lenkt die Aufrufe der Original-Quellen um; der Treiber zeichnet sie als Code auf.
#pragma once
namespace Message {
void K11AddMessage(const char *text, const char *data = nullptr) noexcept;
}
#define AddMessage K11AddMessage
