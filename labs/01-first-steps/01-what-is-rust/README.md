# 🔭 1.1 · Qué es Rust y tu primer proyecto

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1 h | 🔭 `exploration` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Explicar con tus palabras qué problema resuelve Rust y en qué se diferencia de Python o JavaScript.
- Compilar y correr un programa con `cargo run`, y ubicar el ejecutable que produce.
- Leer un error del compilador: dónde está, qué esperaba y qué encontró.
- Comparar un programa compilado en modo desarrollo con uno en modo *release*.
- Crear tu propio proyecto con `cargo new` y reconocer cada archivo que genera.

## 💡 Por qué importa
Rust se usa donde un fallo de memoria o un programa lento cuestan caro: navegadores, sistemas operativos, servicios en la nube y herramientas de línea de comandos. Tiene fama de difícil porque el compilador es exigente. En este lab ves esa exigencia de cerca, desde el primer error, y empiezas a leerla como ayuda y no como castigo.

## 📍 Dónde correr los comandos
Abre una terminal en la carpeta `demo/` de este lab. En VS Code: *Terminal → New Terminal*, y luego:

PowerShell o Bash:

```bash
cd labs/01-first-steps/01-what-is-rust/demo
pwd
```

La ruta que muestra `pwd` tiene que terminar en `demo`. El experimento 4 dice a qué otra carpeta ir.

## 🧠 Conceptos

### Un lenguaje compilado sin recolector de basura
En Python, un programa necesita al intérprete para correr: `python app.py` lee tu código y lo ejecuta línea por línea. Rust funciona de otra forma. Un programa, el **compilador** (`rustc`), traduce todo tu código a un **ejecutable**: un archivo que la computadora corre directo, sin Rust instalado.

Python y JavaScript liberan la memoria que ya no usas con un **recolector de basura** (*garbage collector*), un proceso que corre junto a tu programa. Rust no lo tiene. El compilador revisa con reglas estrictas cuándo se libera cada dato. Así consigue la velocidad de C y C++ sin sus errores de memoria más comunes. Esas reglas son el tema del bloque 2.

### Cargo y el paquete
Escribir `rustc` a mano para cada archivo no escala. **Cargo** es la herramienta oficial que compila, corre, prueba y descarga dependencias. Cumple el papel de `pip` y `pytest` juntos, o de `npm`. Un **paquete** (*package*) de Cargo es una carpeta con dos cosas:

```text
demo/
├── Cargo.toml     nombre, versión, edición y dependencias del paquete
└── src/
    └── main.rs    el código; aquí está la función main, donde empieza el programa
```

La **edición** (*edition*) que declara `Cargo.toml` (`edition = "2024"`) fija qué reglas del lenguaje usa el paquete. Así Rust puede mejorar sin romper el código viejo.

### Perfiles: desarrollo y *release*
Cargo compila con un **perfil** (*profile*). El perfil `dev`, el de siempre, compila rápido y guarda información para depurar. El perfil `release`, con `--release`, tarda más en compilar porque aplica **optimizaciones**: reescribe tu programa para que haga lo mismo en menos pasos. Cada perfil deja su ejecutable en su propia carpeta: `target/debug/` y `target/release/`.

## 📚 Documentación
- [The Rust Programming Language, capítulo 1: Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [The Cargo Book: Package Layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)
- [The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Índice de errores del compilador (E0308 y los demás)](https://doc.rust-lang.org/error_codes/error-index.html)

## 🧭 Escenario
[`demo/`](demo/) es un paquete terminado: [`src/main.rs`](demo/src/main.rs) saluda, cuenta los números primos menores que 20 millones y dice cuánto tardó. No necesitas entender todavía cómo cuenta los primos; mira el recorrido que va desde ese archivo hasta un programa que corre.

```mermaid
flowchart LR
    A[src/main.rs] --> B[cargo build]
    B --> C{¿El compilador<br/>lo acepta?}
    C -- Sí --> D[Ejecutable en target/]
    C -- No --> E[Error en la terminal]
    D --> F[Correr el programa]
```

## 🧪 Experimentos

### Experimento 1 · Compilar y correr
Primero comprueba que tienes Rust (si no, sigue [SETUP.md](../../../SETUP.md)):

PowerShell o Bash:

```bash
cargo --version
```

🔮 **Predict first:** `cargo run` compila y corre el programa. Además de imprimir en la terminal, ¿deja algo nuevo dentro de `demo/`? Anota qué esperas encontrar.

PowerShell o Bash:

```bash
cargo run
ls
```

<details><summary>👀 Qué deberías ver</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1. El tiempo cambia según tu computadora.

```text
   Compiling rust-lab-1-1-demo v0.1.0 (…\demo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.59s
     Running `target\debug\rust-lab-1-1-demo.exe`
Hola desde Rust
Primos menores que 20000000: 1270607
Tiempo: 442 ms
```

Las tres primeras líneas son de Cargo: *Compiling* (compilando), *Finished* (terminó, con el perfil `dev`) y *Running* (corriendo el ejecutable). Las tres últimas son de tu programa. `ls` muestra una carpeta nueva, `target/`, con todo lo que produjo la compilación. `target/` no se sube al repositorio: `.gitignore` lo excluye. El archivo `Cargo.lock` ya estaba: anota las versiones exactas de las dependencias (este paquete no tiene ninguna) y sí se sube. Si corres `cargo run` otra vez, Cargo no vuelve a compilar: el código no cambió.
</details>

### Experimento 2 · Un error en código que nunca se ejecuta
Abre [`src/main.rs`](demo/src/main.rs) y agrega estas líneas justo antes de la última `}` de la función `main`:

```rust
    if primes == 0 {
        let message: u32 = "no hay primos";
        println!("{message}");
    }
```

La segunda línea tiene un error a propósito: declara un número (`u32`) y le asigna un texto. Pero siempre hay primos, así que ese `if` nunca entra.

🔮 **Predict first:** en Python, un error dentro de un `if` que nunca se cumple no impide correr el programa. Aquí, al hacer `cargo run`, ¿se imprime `Hola desde Rust`? Anota sí o no, y por qué.

PowerShell o Bash:

```bash
cargo run
```

<details><summary>👀 Qué deberías ver</summary>

```text
error[E0308]: mismatched types
  --> src\main.rs:17:28
   |
17 |         let message: u32 = "no hay primos";
   |                      ---   ^^^^^^^^^^^^^^^ expected `u32`, found `&str`
   |                      |
   |                      expected due to this

For more information about this error, try `rustc --explain E0308`.
error: could not compile `rust-lab-1-1-demo` (bin "rust-lab-1-1-demo") due to 1 previous error
```

No se imprime nada del programa. El compilador revisa **todo** el código antes de producir el ejecutable, se cumpla o no cada `if`. Si encuentra un error, no hay ejecutable que correr. Es la trampa de quien viene de Python o JavaScript: allí ese error habría esperado, escondido, hasta el día en que el `if` se cumpliera.

Cómo leer el error:
- `error[E0308]: mismatched types` dice qué pasó: tipos que no coinciden. El código `E0308` sirve para buscarlo en el índice de errores o con `rustc --explain E0308`.
- `--> src\main.rs:17:28` dice dónde: archivo, línea 17, columna 28. En Bash la ruta sale con `/`.
- Las marcas `^^^` y `---` señalan lo que encontró (`&str`, un texto) y lo que esperaba por tu declaración (`u32`).
</details>

Ahora deja el archivo como estaba:

PowerShell o Bash:

```bash
git restore src/main.rs
```

### Experimento 3 · Desarrollo contra *release*
🔮 **Predict first:** compilado con `--release`, ¿cuántas veces más rápido cuenta los primos el mismo programa? Elige una opción: igual, unas 2 veces, unas 10 veces o unas 100 veces.

PowerShell o Bash:

```bash
cargo run --release
```

<details><summary>👀 Qué deberías ver</summary>

```text
   Compiling rust-lab-1-1-demo v0.1.0 (…\demo)
    Finished `release` profile [optimized] target(s) in 0.69s
     Running `target\release\rust-lab-1-1-demo.exe`
Hola desde Rust
Primos menores que 20000000: 1270607
Tiempo: 40 ms
```

En la máquina de verificación bajó de unos 450 ms a entre 35 y 70 ms: unas 10 veces más rápido, con el mismo código. Por eso los tiempos medidos en modo `dev` no dicen nada sobre producción, y lo que se entrega se compila siempre con `--release`.
</details>

El ejecutable no necesita a Cargo. Córrelo directo:

PowerShell:

```powershell
.\target\release\rust-lab-1-1-demo.exe
```

Bash (en Linux y macOS el archivo no lleva `.exe`; en Git Bash funciona con o sin él):

```bash
./target/release/rust-lab-1-1-demo
```

<details><summary>👀 Qué deberías ver</summary>

La misma salida, sin las líneas de Cargo. Ese archivo puede copiarse a otra computadora con el mismo sistema operativo y corre sin Rust instalado. Compara los tamaños con `ls target\debug\*.exe, target\release\*.exe` en PowerShell (columna `Length`) o con `ls -l target/debug target/release` en Bash (quinta columna). En la máquina de verificación, el ejecutable de `dev` pesaba unos 5 MB y el de `release` unos 1,2 MB.
</details>

### Experimento 4 · Tu propio proyecto
Crea un paquete nuevo **fuera de este repositorio**, en tu carpeta de usuario:

PowerShell o Bash:

```bash
cd ~
cargo new hello-rust
cd hello-rust
```

Lista lo que creó, incluidos los archivos ocultos.

PowerShell:

```powershell
ls -Force
```

Bash:

```bash
ls -a
```

🔮 **Predict first:** antes de abrir `src/main.rs`, ¿qué crees que imprime un paquete recién creado?

PowerShell o Bash:

```bash
cargo run
```

<details><summary>👀 Qué deberías ver</summary>

```text
    Creating binary (application) `hello-rust` package
```

`cargo new` crea `Cargo.toml`, `src/main.rs`, un `.gitignore` y un repositorio Git (`.git`). *Binary (application)* quiere decir que el paquete produce un programa que se ejecuta. Su `main.rs` trae el clásico:

```rust
fn main() {
    println!("Hello, world!");
}
```

`fn main()` declara la función donde empieza todo programa. `println!` imprime una línea; el `!` indica que es una **macro** (*macro*), un código que genera código. Por ahora basta con saber que se escribe así. `cargo run` imprime `Hello, world!`.
</details>

Cambia el texto de `println!`, guarda y vuelve a correr `cargo run`. Esta vez Cargo sí recompila, porque el código cambió.

## 💼 En proyectos reales
- `cargo check` revisa el código sin producir el ejecutable, y es más rápido que `cargo build`. Los equipos lo corren seguido mientras escriben; el editor (VS Code con rust-analyzer) hace lo mismo en cada guardado.
- Nadie mide rendimiento en modo `dev`. Los pipelines de CI (*continuous integration*: pruebas automáticas en cada cambio) compilan con `--release` lo que se va a desplegar.
- `Cargo.lock` se sube al repositorio en los programas, para que todos compilen con las mismas versiones. Hoy Cargo recomienda subirlo también en las bibliotecas; antes se dejaba fuera, y verás repositorios de los dos tipos.

## 🧹 Limpieza
Borra lo que compilaste en `demo/` y el paquete de práctica.

PowerShell:

```powershell
cd ~
Remove-Item -Recurse -Force hello-rust
```

Bash:

```bash
cd ~
rm -rf hello-rust
```

Después vuelve a la carpeta `demo/` y corre `cargo clean`: borra `target/` (a veces pesa cientos de MB).

## 🎤 Autoevaluación
1. Un compañero dice: «Rust es rápido porque no revisa nada mientras corre». ¿Qué parte es cierta y qué parte no?
2. ¿Por qué el error del experimento 2 apareció aunque esa línea nunca se iba a ejecutar? ¿Qué ventaja tiene eso en un equipo?
3. Le pasas a alguien `target/debug/…exe` para medir el rendimiento. ¿Qué le dirías?
4. ¿Qué diferencia hay entre `cargo build`, `cargo run` y `cargo check`?
5. Un error dice `--> src/lib.rs:42:7`. ¿Qué te dice cada parte?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas después de responder la autoevaluación</summary>

1. Es cierto que no tiene recolector de basura corriendo junto al programa. No es cierto que no revise nada: revisa muchísimo, pero **antes** de correr, al compilar. Por eso el error del experimento 2 frenó todo.
2. El compilador revisa todo el programa, no solo el camino que se ejecuta. Un error escondido en un caso raro aparece en tu máquina y no en producción el día que ese caso ocurre.
3. Que compile con `cargo build --release` y mida el ejecutable de `target/release/`: en el experimento 3, `dev` fue unas 10 veces más lento.
4. `cargo build` compila y deja el ejecutable. `cargo run` compila si hace falta y lo corre. `cargo check` solo revisa que compile, sin producir el ejecutable.
5. El archivo (`src/lib.rs`), la línea (42) y la columna (7) donde empieza el problema.
</details>
