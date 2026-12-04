# Duckling Calc

**Professionelle Mathematik-, Grafik-, 3D-, Tabellen-, Koordinaten-, Vektor- & CAS-Rechner-Suite für DucklingOS (Linux), Windows (Setup-Installer & `.exe`) und Web (WebAssembly).**  
Entwickelt in 100 % Rust von **The Duckling Group** — ohne Electron-Overhead, mit eingebetteter mathematischer Unicode-Typografie und komplett sauberem Start ohne vorinstallierte Demo-Funktionen.

---

## Alle 9 Module (identisch auf Linux, Windows & Web)

| Modul | Beschreibung |
|:------|:-------------|
| **1. Rechner** *(Standard & Wissenschaftlich)* | Vollwertiger Alltags- und Wissenschaftsrechner mit großem Dual-Tastenfeld, Sofort-Vorschau, exakter Bruch-, Wurzel- (`√3 / 2`) und `π`-Darstellung, `DEG / RAD / GON`, `2nd (INV)` & `HYP`, Speicherregistern (`MC, MR, M+, M−, ANS`), Naturkonstanten sowie direktem Zugriff auf Ableitung, Integral, Gleichungslöser und Primfaktorzerlegung. |
| **2. Grafik 2D** *(Unendlicher Zoom & GeoGebra-Werkzeuge)* | Aufgeteilt in **Algebra**, **Werkzeuge** (19 interaktive Geometrie- & Analysewerkzeuge) und **Wertetabelle** mit **unendlichem Rein- & Rauszoomen (`10⁻²⁹⁰` bis `10⁺²⁹⁰`)** und adaptiven Achsenbeschriftungen. Unterstützt explizite Funktionen, abschnittsweise Funktionen (`Wenn(...)`), implizite Kurven, Ungleichungen, Polar- & Parameterkurven sowie direkte Befehle (`Ableitung`, `Stammfunktion`, `Integral`, `Tangente`, `Nullstelle`, `Extremum`, `Wendepunkt`, `Schnittpunkt`, `Taylorpolynom`, `Kreis`). |
| **3. 3D-Rechner** *(Unendlicher 3D-Zoom & Körper)* | Aufgeteilt in **Algebra (3D)** und **3D-Körper & Werkzeuge** mit skaleninvariantem **unendlichem 3D-Zoom (`Auto-Zoom`)**. Zeichnet explizite Flächen `z = f(x, y)`, **implizite 3D-Flächen & Ebenen `F(x, y, z) = G(x, y, z)`** (Marching Tetrahedra), 3D-Raumkurven, **Rotationskörper** sowie **alle 13 geometrischen 3D-Körper**. |
| **4. Terme & GS** *(Schritt-für-Schritt-Lösungsweg)* | **1) Term- & Gleichungsrechner:** Vereinfacht Klammerterme, erkennt 1./2./3. Binomische Formel, kürzt Bruchterme, faktorisiert Polynome (inkl. Polynomdivision) und löst lineare, quadratische (Mitternachts- & pq-Formel) sowie höhere Gleichungen **Schritt für Schritt inkl. Probe**. **2) Gleichungssystem-Rechner (GS / LGS):** Löst `2×2`- bis `6×6`- sowie nichtlineare Gleichungssysteme **Schritt für Schritt** wahlweise per **Gauß-/Additionsverfahren**, **Einsetzungsverfahren**, **Gleichsetzungsverfahren** oder **Cramerscher Regel**. |
| **5. Tabellen** *(Excel-Tabellenrechner)* | Interaktive Tabellenkalkulation (`A1`–`Z200`) mit `fx`-Formelleiste, relativen & absoluten Zellbezügen (`A1`, `$B$1`), Bereichsformeln (`=SUMME(A1:A10)`, `=MITTELWERT(...)`, `=MIN(...)`, `=MAX(...)`, `=ANZAHL(...)`, `=MEDIAN(...)`, `=STABW(...)`, `=WENN(...)`, `=RUNDEN(...)`, `=SUMMENPRODUKT(...)`, `=KORREL(...)`, `=RMZ(...)`), relativem Formel-Auto-Fill, Sortierung, CSV-Import/Export und Live-Diagrammen. |
| **6. Koordinaten** *(Koordinaten-Tabellen-Rechner)* | **1)** 2D/3D-Punkte-, Strecken- & Polygon-Koordinatentabelle mit Polar-Umrechnung `(r, φ°)`, Streckenlängen, Steigungen, Schwerpunkt `S`, Gaußscher Polygonfläche `A`, Koordinatentransformationen und unendlich zoombarem Klick-Koordinatensystem. **2)** Funktions-Koordinatentabelle `(x ↦ f(x), f'(x), g(x))`. |
| **7. CAS** | Symbolisches & numerisches Computer-Algebra-System: exakte symbolische Ableitungen, symbolische Stammfunktionen, bestimmte Integrale, Gleichungslöser, Extrem- & Wendepunktanalyse, Taylorpolynome, Grenzwerte und komplexe Zahlen. |
| **8. Vektoren & Matrizen** | Vektoralgebra im `ℝ² / ℝ³` (Skalarprodukt, Winkel, Kreuzprodukt, Flächen, Projektion, Spatprodukt, Ebenen in Koordinatenform & HNF, Geraden & Durchstoßpunkte) sowie Matrizenrechner (`A ± B`, `A · B`, `Aᵀ`, `det(A)`, `A⁻¹`, Gauß-Jordan-RREF mit Rechenschritten, Eigenwerte & LGS-Löser `A · x = b`). |
| **9. Statistik** | Interaktiver **Wahrscheinlichkeitsrechner** (Normal- & Binomialverteilung), deskriptive Statistik, 5 Regressionsmodelle, 10-Kategorien-Einheitenumrechner, CODATA-Konstanten und 64-Bit-Programmiererrechner (`HEX / DEC / OCT / BIN`). |

---

## Installation & Plattformen

### Windows 10 / 11 (Setup-Installer ohne UAC-/SmartScreen-Warnung)
- **Variante A — Sofort-Installation per PowerShell (ohne Browser-SmartScreen-Blockade & ohne Admin-Zwang):**
  ```powershell
  irm https://github.com/The-duckling-Group/Calculing/releases/latest/download/install-windows.ps1 | iex
  ```
- **Variante B — Klassischer Setup-Assistent:** `DucklingCalc-Setup-2.0.1-x86_64.exe` (installiert benutzerfreundlich nach `%LOCALAPPDATA%\Programs\DucklingCalc` inklusive Startmenü, Desktop-Icon & Deinstallationsprogramm in den Windows-Einstellungen, mit eingebettetem `asInvoker`-Manifest & `VERSIONINFO`).
- **Variante C — Portabel:** `DucklingCalc.exe` (einzelne ausführbare Datei ohne Installation).

### DucklingOS / Arch Linux (KDE Plasma Wayland & X11)
```bash
chmod +x arch/install-arch.sh
./arch/install-arch.sh
```
Oder über `makepkg`:
```bash
cd arch && makepkg -si
```

### Web-Version (Browser / PWA)
Vollständige WebAssembly/WebGL2-Version mit allen 8 Modulen:
- Live auf GitHub Pages: **https://the-duckling-group.github.io/Calculing/**
- Oder lokal aus `duckling-calc-web-2.0.1.zip` über jeden statischen Webserver (`python3 -m http.server 8080`).

### Alle Plattformen aus dem Quellcode bauen
```bash
./scripts/build-all.sh
```

---

## Lizenz
MIT OR Apache-2.0 — © The Duckling Group
