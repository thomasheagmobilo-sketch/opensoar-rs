// Stummel nur fuer den Referenzbau (nicht uebersetzte Infrastruktur): Sprache = Identitaet, wie ohne Uebersetzungskatalog.
const char *gettext(const char *text) { return text; }
#ifdef __ANDROID__
// /opt/homebrew/include/libintl.h macht aus gettext libintl_gettext; Android hat kein libintl.
extern "C" char *libintl_gettext(const char *text) { return const_cast<char *>(text); }
// w8a: Device/Config.cpp (Android-Zweig) fragt Bluetooth-Namen per JNI; im Pruefer gibt es keine JVM, bluetooth_helper bleibt nullptr
// und wird von den Treibern nie gebraucht (nur Port-Namen). Nur Linkstummel.
#include "Android/BluetoothHelper.hpp"
BluetoothHelper *bluetooth_helper = nullptr;
namespace Java { JavaVM *jvm = nullptr; }
const char *BluetoothHelper::GetNameFromAddress(JNIEnv *, const char *) const noexcept { return nullptr; }
#endif
// w7a: Message::AddMessage ist nur UI (Meldungsfenster), von StaticParser.cpp (PFLAE) aufgerufen, ohne Rueckgabewert.
// w8a: der Stummel merkt sich die Meldungen (Text|Daten;), damit der Treibervergleich sie pruefen kann.
#include <string>
std::string w8a_messages;
namespace Message { void AddMessage(const char *a, const char *b) noexcept { w8a_messages += a; w8a_messages += '|'; w8a_messages += b ? b : "<null>"; w8a_messages += ';'; } }
class Port; class OperationEnvironment;
// w9w: LogError (LogFile.cpp, nur Protokolldatei) zaehlt Aufrufe; der Treiber gibt den Zaehler aus.
#include <exception>
int stub_logerror_count = 0;
__attribute__((weak)) void LogError(std::exception_ptr, const char *) noexcept { ++stub_logerror_count; }   // weak: drv_topo bringt eigenes LogError mit (Merge w9t+w9w)
