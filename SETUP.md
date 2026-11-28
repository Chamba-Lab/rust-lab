# 🛠️ Preparar tu entorno

Necesitas Rust (con Cargo), Git y un editor. Los labs se verificaron con **Rust 1.100.1**; el repositorio lo fija en `rust-toolchain.toml`, así que no eliges la versión a mano.

## 1. Instala rustup
`rustup` es el instalador oficial de Rust: instala el compilador, Cargo y las herramientas, y cambia de versión cuando un proyecto lo pide.

**Windows:** descarga y corre `rustup-init.exe` desde [rustup.rs](https://rustup.rs). Acepta la opción por defecto. Si no tienes las herramientas de compilación de Visual Studio, el instalador ofrece instalarlas: di que sí (son necesarias para enlazar los ejecutables en Windows).

**macOS y Linux:** en una terminal:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Cierra la terminal y abre una nueva, para que tome el `PATH` nuevo.

## 2. Clona el repositorio y deja que instale la versión del curso
PowerShell o Bash:

```bash
git clone https://github.com/Chamba-Lab/rust-lab.git
cd rust-lab
cargo --version
```

La primera vez, dentro del repositorio, rustup descarga Rust 1.100.1 con Clippy y rustfmt (lo pide `rust-toolchain.toml`). Tarda unos minutos. Al final tienes que ver:

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

## 3. Comprueba todo
PowerShell o Bash, desde la carpeta del repositorio:

```bash
rustc --version
cargo --version
git --version
```

| Herramienta | Versión esperada |
|---|---|
| `rustc` | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| `cargo` | `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| `git` | cualquiera reciente |

Si `rustc` muestra otra versión, estás fuera de la carpeta del repositorio: fuera de ella rige tu versión por defecto, y está bien para practicar, pero los labs se corren adentro.

## 4. El editor
Recomendamos [VS Code](https://code.visualstudio.com) con la extensión **rust-analyzer** (de *The Rust Programming Language*). Marca los errores mientras escribes, sin esperar a compilar, y muestra el tipo de cada variable.

## Si algo falla
- **`cargo` no se reconoce:** cierra y vuelve a abrir la terminal (y VS Code). rustup agrega `~/.cargo/bin` al `PATH` solo en terminales nuevas.
- **En Windows, `linker 'link.exe' not found`:** faltan las herramientas de compilación de Visual Studio. Vuelve a correr `rustup-init.exe` y acepta instalarlas, o instala *Build Tools for Visual Studio* con la carga de trabajo «Desarrollo para el escritorio con C++».
