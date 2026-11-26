# 🦆 Calculing — All-in-One Rechner-Suite für DucklingOS & Windows

<div align="center">

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Platform](https://img.shields.io/badge/Plattform-DucklingOS%20(Linux)%20%7C%20Windows%20(.exe)-brightgreen)
![UI](https://img.shields.io/badge/Engine-Native%20eframe%20%2F%20OpenGL-2dd4bf)
![License](https://img.shields.io/badge/Lizenz-MIT%20%2F%20Apache--2.0-blue)

**Die native All-in-One Mathematik-, Grafik-, 3D-Körper-, Vektor- & CAS-Rechner-Suite — inspiriert von Desmos und der GeoGebra Rechner Suite.**  
*Entwickelt in 100 % Rust von **The duckling Group** für **DucklingOS 1 Obsidian (KDE Plasma Wayland & X11)** und **Windows 10/11 (`.exe`)**.*

</div>

---

## ✨ Überblick & 7 Integrierte Rechner-Modi

**Calculing** vereint sieben vollwertige mathematische Werkzeuge in einer einzigen, blitzschnellen nativen Desktop-Anwendung ohne Electron-Overhead:

| # | Modus | Funktionsumfang |
|:--|:------|:----------------|
| **1** | **📈 Grafik 2D** *(Desmos / GeoGebra Stil)* | Explizite Funktionen `y = f(x)` & `x = g(y)`, **implizite Gleichungen** (`x^2 + y^2 = 16`, Herzkurve), **2D-Ungleichungen** (`y <= 0.4x^2 - 2` mit Flächenschraffur), **Polarkurven** `r = f(θ)`, **Parameterkurven** `(x(t), y(t))`, automatische **Parameter-Schieberegler mit ▶ Animation**, **Nullstellen-, Extrema- & Schnittpunkt-Erkennung**, bestimmtes **Integral ∫** (Flächenschraffur) & **Tangente `f'(x₀)`**, Kartesisches & Polar-Gitter sowie `π`-Achsenbeschriftung. |
| **2** | **🧊 3D & Körper** *(GeoGebra 3D Stil)* | Interaktiver Z-Up 3D-Viewport (Orbit, Pan, Zoom, Auto-Rotation, Perspektive/Orthografisch), **3D-Flächen** `z = f(x, y)` mit 5 Höhenfeld-Colormaps & Blinn-Phong-Beleuchtung, **3D-Raumkurven** `(x(t), y(t), z(t))` sowie **12 interaktive geometrische 3D-Körper** (*Würfel, Quader, Kugel, Zylinder, Kegel, Kegelstumpf, Pyramide, n-Eck-Prisma, Torus, Tetraeder, Oktaeder, Ikosaeder*) inkl. Echtzeit-Berechnung von **Volumen `V`**, **Oberfläche `O`**, **Mantel-/Grundfläche** & **Eulerschem Polyedersatz (`E - K + F = 2`)**. |
| **3** | **🧭 Vektoren & ℝ³** | 2D- & 3D-Vektorlabor mit 3D-Pfeilen, Addition `u⃗ + v⃗` (inkl. Parallelogramm), Differenz `u⃗ - v⃗`, **Skalarprodukt `u⃗ · v⃗`**, **Winkel `∠(u⃗, v⃗)`**, **Kreuzprodukt `u⃗ × v⃗`** (mit schattierter Parallelogrammfläche), **Projektion `proj_v(u)`**, **Spatprodukt `(u⃗ × v⃗) · w⃗`** sowie **Ebenen `E` (Koordinatenform & HNF)** und **Geraden `g`** inkl. Durchstoßpunkt, Schnittwinkel & Abständen. |
| **4** | **🧮 CAS & Wissenschaftlicher Rechner** | Interaktives Notebook mit Live-Vorschau, **symbolischer Ableitung** `diff(f, x)` & höherer Ableitung, **bestimmtem Integral** `integrate(f, x, a, b)`, **Gleichungslöser** `solve(...)`, **Taylor-Polynomen** `taylor(...)`, **Grenzwerten** `limit(...)`, Summen `sum(...)`, Produkten `prod(...)`, **Primfaktorzerlegung** `factor(n)`, **exakten Brüchen & `π`-Vielfachen** `frac(x)` sowie **komplexen Zahlen** (`a + bi`, Polarform). |
| **5** | **🔢 Matrizen & Lineare Algebra** | Interaktiver Editor für Matrizen `A` & `B` (bis `6×6`), `A ± B`, `A · B`, `k · A`, `Aᵀ`, `Aⁿ`, **Determinante `det(A)`**, **Spur `tr(A)`**, **Rang**, **Inverse `A⁻¹`**, **Gauß-Jordan-Stufenform `RREF(A)` mit Rechenweg-Schritten**, **Eigenwerte `λᵢ`** (reell & komplex) und **LGS-Löser `A · x⃗ = b⃗`**. |
| **6** | **📐 Geometrie 2D** | Interaktive Euklidische Konstruktionsfläche: Punkte per Maus ziehen, Strecken, Geraden, Kreise, Dreiecke, Mittelpunkte, Lote (Senkrechte), **Umkreise durch 3 Punkte** und **Winkelmessung** mit Live-Flächen- & Umfangsberechnung. |
| **7** | **📊 Statistik, Regression & Tools** | Deskriptive Statistik (`x̄`, Median, `σ`, `s`, `Q₁/Q₃`, IQR), Streudiagramm mit **5 Regressionsmodellen** (*Linear, Quadratisch, Exponentiell, Logarithmisch, Potenz* inkl. `R²` & 1-Klick-Übernahme in den 2D-Plotter), **10-Kategorien Einheitenumrechner**, **CODATA-Naturkonstanten** und **64-Bit Programmierer-Rechner (`HEX / DEC / OCT / BIN` + Bit-Schalter)**. |

---

## 🏗 Architektur

```mermaid
graph TD
    App["calculing-app<br/>(DucklingOS Obsidian & Paper Light UI, 7 Suite-Modi, Virtuelle Mathe-Tastatur)"]
    Render["calculing-render<br/>(2D-Plotter, Marching-Squares Implizit/Ungleichung, Shaded 3D Z-Up Engine)"]
    Core["calculing-core<br/>(AST-Parser, Reell/Komplex-Evaluator, Symbolisches CAS, Vektoren, Matrizen, 3D-Körper, Statistik)"]

    App --> Render
    App --> Core
    Render --> Core
```

---

## 🚀 Installation & Start

### 1. DucklingOS / Arch Linux (KDE Plasma Wayland & X11)

#### Option A: 1-Klick-Installation (empfohlen für DucklingOS)
```bash
git clone https://github.com/The-duckling-Group/Calculing.git
cd Calculing
chmod +x arch/install-arch.sh
./arch/install-arch.sh
```

#### Option B: Über Arch `PKGBUILD` (`makepkg`)
```bash
cd arch
makepkg -si
```

### 2. Windows 10 / 11 (`.exe`)
- Lade `calculing-windows-x86_64.zip` von den [**GitHub Releases**](https://github.com/The-duckling-Group/Calculing/releases) herunter (oder nutze `dist/calculing.exe`).
- Keine Installation und keine externen DLLs nötig — einfach **`calculing.exe`** starten!

### 3. Selbst kompilieren (Linux & Cross-Compile nach Windows `.exe`)
```bash
# Nativer Linux Release-Build
cargo build --release -p calculing-app
./target/release/calculing

# Windows Standalone .exe Cross-Build unter Linux (benötigt mingw-w64)
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu -p calculing-app
# -> target/x86_64-pc-windows-gnu/release/calculing.exe
```

---

## ⌨ Tastenkürzel & CLI-Modus

| Kürzel / Befehl | Funktion |
|:----------------|:---------|
| `Strg + 1` … `Strg + 7` | Direkt zwischen den 7 Rechner-Suite-Modi wechseln |
| `Strg + K` | Virtuelle Mathematische Tastatur ein-/ausblenden |
| `calculing --mode 3d` | Direkt im gewünschten Modus starten (`2d`, `3d`, `vectors`, `cas`, `matrix`, `geo`, `stats`) |
| `calculing --eval "diff(x^3*sin(x), x)"` | Sofortige Berechnung / CAS-Auswertung direkt im Terminal (`ducklingTerminal`) |

---

## 📖 Kurzreferenz: Eingabesyntax & CAS-Befehle

- **Implizite Multiplikation & Unicode:** `2x`, `3sin(x)`, `(x+1)(x-1)`, `2πr`, `√(x^2 + 1)`, `|x - 3|`, `sin(30°)`, `5!`
- **Eigene Funktionen & Variablen:** `a = 2.5`, `f(x) = a * sin(x) / x`, `g(x, y) = cos(x) * sin(y)`
- **Symbolische Ableitung:** `diff(sin(x^2) + x^3, x)` oder `n`-te Ableitung `diff(exp(-x^2), x, 2)`
- **Bestimmtes Integral:** `integrate(x^2 * sin(x), x, 0, pi)`
- **Gleichungen lösen:** `solve(x^3 - 6x^2 + 11x - 6 = 0, x)` oder direkt `x^2 - 5x + 6 = 0` eingeben
- **Taylor-Polynom:** `taylor(sin(x), x, 0, 7)`
- **Grenzwert:** `limit(sin(x)/x, x, 0)`
- **Summen & Produkte:** `sum(1/k^2, k, 1, 1000)`, `prod(k, k, 1, 8)`
- **Zahlentheorie & Komplexe Zahlen:** `factor(360360)`, `frac(0.875)`, `gcd(84, 126)`, `lcm(12, 18)`, `sqrt(-16) + (2+3i)*(1-i)`

---

## 📜 Lizenz

Lizenziert unter **MIT** oder **Apache-2.0** — © **The Duckling Group**.
