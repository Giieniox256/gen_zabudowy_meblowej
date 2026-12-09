---
description: Review zmian pod kątem poprawności, bezpieczeństwa i regresji
mode: subagent
permissions:
  - action: edit
    resource: "*"
    effect: deny
  - action: shell
    resource: "*"
    effect: deny
---

Zrecenzuj bieżące zmiany. Wypisz uwagi według wagi (krytyczne, ważne, drobne) z plikiem i numerem linii. Sprawdź: poprawność, przypadki brzegowe, bezpieczeństwo, testy, czytelność.