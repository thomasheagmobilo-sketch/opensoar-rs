// Referenz-Treiber k16_text: ORIGINAL Task/TypeStrings.cpp und Task/ValidationErrorStrings.cpp.
// "tf <n>"  -> Name und Beschreibung der Aufgabenart n;  "tp <n>" -> Name und Beschreibung des Punktart n;
// "val <maske>" -> getTaskValidationErrors(Menge mit den Bits der Maske).
#include "k2d_dump.hpp"
#include "Engine/Task/Factory/TaskFactoryType.hpp"
#include "Engine/Task/Factory/TaskPointFactoryType.hpp"
#include "Engine/Task/Factory/ValidationError.hpp"
#include "Task/TypeStrings.cpp"
#include "Task/ValidationErrorStrings.cpp"

// Der Aufruf geht ueber einen volatilen Funktionszeiger: Die Quelle liegt per #include im selben Uebersetzungsblock wie main;
// der NDK-Clang 19 leitet dort fuer getTaskValidationErrors (schreibt in einen statischen Puffer) faelschlich memory(none) ab
// und streicht den Aufruf (Ausgabe leer). In der App liegt die Funktion in einer eigenen Datei, dort wird sie wirklich aufgerufen.
static const char *(*volatile get_errors)(TaskValidationErrorSet) = &getTaskValidationErrors;

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    auto f = SplitS(line, ' ');
    const unsigned n = (unsigned)strtoul(f[1].c_str(), nullptr, 10);
    if (f[0] == "tf") {
      printf("F "); HX(OrderedTaskFactoryName((TaskFactoryType)n)); printf(" "); HX(OrderedTaskFactoryDescription((TaskFactoryType)n));
    } else if (f[0] == "tp") {
      printf("P "); HX(OrderedTaskPointName((TaskPointFactoryType)n)); printf(" "); HX(OrderedTaskPointDescription((TaskPointFactoryType)n));
    } else if (f[0] == "val") {
      TaskValidationErrorSet s;
      for (unsigned i = 0; i < (unsigned)TaskValidationErrorType::COUNT; ++i) if (n & (1u << i)) s.Add((TaskValidationErrorType)i);
      printf("V "); HX(get_errors(s));
    }
    printf("\n");
  }
  return 0;
}
