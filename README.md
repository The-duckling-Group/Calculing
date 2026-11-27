# Duckling Calc

**Professionelle native Mathematik-, Grafik-, 3D-, Vektor- & CAS-Rechner-Suite für DucklingOS (Linux) und Windows (`.exe`).**  
Entwickelt in 100 % Rust von **The Duckling Group** — ohne Electron-Overhead, mit eingebetteter mathematischer Unicode-Typografie und sofort startbereitem, aufgeräumtem Arbeitsbereich.

---

## Funktionsumfang

| Modul | Beschreibung |
|:------|:-------------|
| **1. Rechner** *(Standard & Wissenschaftlich)* | Vollwertiger Alltags- und Wissenschaftsrechner mit großem Dual-Tastenfeld, Sofort-Vorschau, exakter Bruch-, Wurzel- (`√3 / 2`) und `π`-Darstellung, `DEG / RAD / GON`, `2nd (INV)` & `HYP`, Speicherregistern (`MC, MR, M+, M−, ANS`), Naturkonstanten sowie direktem Zugriff auf Ableitung, Integral, Gleichungslöser und Primfaktorzerlegung. |
| **2. Grafik 2D** *(GeoGebra-Suite-Aufbau)* | Aufgeteilt in **Algebra**, **Werkzeuge** (19 interaktive Geometrie- & Analysewerkzeuge auf derselben Ebene) und **Wertetabelle**. Unterstützt explizite Funktionen, abschnittsweise Funktionen (`Wenn(x < 0, -x, x^2)`), implizite Kurven, Ungleichungen, Polar- & Parameterkurven, unabhängige Achsenskalierung (`Shift + Mausrad`) sowie direkte Befehle (`Ableitung(f)`, `Stammfunktion(f)`, `Integral(f, a, b)`, `Tangente(x0, f)`, `Nullstelle(f)`, `Extremum(f)`, `Wendepunkt(f)`, `Schnittpunkt(f, g)`, `Taylorpolynom`, `Kreis`). |
| **3. 3D-Rechner** | Aufgeteilt in **Algebra (3D)** und **3D-Körper & Werkzeuge**. Zeichnet explizite Flächen `z = f(x, y)`, **beliebige implizite 3D-Flächen & Ebenen `F(x, y, z) = G(x, y, z)`** (Kugeln, Zylinder, Kegel, Hyperboloide via Marching Tetrahedra), 3D-Raumkurven, 3D-Punkte/Vektoren, **Rotationskörper um die x-Achse** sowie **alle 13 geometrischen 3D-Körper** (inkl. aller 5 Platonischen Körper) mit Volumen-, Oberflächen- und Euler-Formeln. |
| **4. CAS** | Symbolisches & numerisches Computer-Algebra-System: exakte symbolische Ableitungen (beliebiger Ordnung), symbolische Stammfunktionen, bestimmte Integrale, Gleichungslöser, Extrem- & Wendepunktanalyse, Taylorpolynome, Grenzwerte, komplexe Zahlen und Zahlentheorie. |
| **5. Vektoren & Matrizen** | Vektoralgebra im `ℝ² / ℝ³` (Skalarprodukt, Winkel, Kreuzprodukt, Parallelogrammfläche, Projektion, Spatprodukt, Ebenen in Koordinatenform & HNF, Geraden, Durchstoßpunkte & Abstände) sowie Matrizenrechner (`A ± B`, `A · B`, `Aᵀ`, `det(A)`, `A⁻¹`, Gauß-Jordan-RREF mit Rechenschritten, Eigenwerte & LGS-Löser `A · x = b`). |
| **6. Statistik & Einheiten** | Interaktiver **Wahrscheinlichkeitsrechner** (Normal- & Binomialverteilung mit schattierter Dichtekurve / Histogramm), deskriptive Statistik, 5 Regressionsmodelle, 10-Kategorien-Einheitenumrechner, CODATA-Konstanten und 64-Bit-Programmiererrechner (`HEX / DEC / OCT / BIN`). |

---

## Installation & Build

### DucklingOS / Arch Linux (KDE Plasma Wayland & X11)
```bash
chmod +x arch/install-arch.sh
./arch/install-arch.sh
```
Oder über `makepkg`:
```bash
cd arch && makepkg -si
```

### Windows 10 / 11 (`DucklingCalc.exe`)
Portables `PE32+` Einzel-Executable ohne externe Laufzeit-DLLs (`dist/DucklingCalc.exe` bzw. `duckling-calc-windows-x86_64.zip`).

### Aus dem Quellcode kompilieren (Linux & Windows Cross-Compile)
```bash
./scripts/build-all.sh
```

---

## Lizenz
MIT OR Apache-2.0 — © The Duckling Group
