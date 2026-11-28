# 🦀 Rust desde cero

Aprende Rust desde lo básico hasta un primer servicio web: tipos y funciones, *ownership* y préstamos (la idea que hace a Rust distinto), modelar datos, manejar errores, traits y genéricos, una herramienta de línea de comandos y, al final, concurrencia y `async`. Es para quien ya programa en otro lenguaje (Python, JavaScript, Java) y nunca usó Rust.

Solo necesitas Rust instalado: sin contenedores ni servicios aparte. **El plan completo está en el [sílabo](SYLLABUS.md); los labs se construyen bloque por bloque.**

| 🧱 Bloques | 🧪 Labs | ⏱️ Por lab | 🛠️ Stack |
|---|---|---|---|
| 7 | 36 + 7 proyectos | 1–2 h | Rust 1.100.1 · edición 2024 · Cargo |

## 🚀 Empieza
1. Instala todo con [SETUP.md](SETUP.md).
2. Trabaja en tu fork del repositorio, o en tu propia rama (`git switch -c solutions/tu-nombre`). Si al hacer `git add` ves `CRLF will be replaced by LF`, no es un error: el repositorio guarda los fines de línea como LF (lo fija `.gitattributes`).
3. Abre el [SYLLABUS.md](SYLLABUS.md) y empieza por el lab 1.1.

> [!TIP]
> ¿No usas un agente de código? Estudia con Claude, ChatGPT o Gemini como tutor: mira [TUTOR.md](TUTOR.md).

## 🧭 Cómo funcionan los labs
- 🧩 **Reto:** completas funciones en `starter/src/lib.rs`, que empiezan como `todo!()`. Las pruebas del lab (`cargo test`) dicen si están bien: tu trabajo es ponerlas en verde. `solution/` está a la vista a propósito: tú decides cuándo mirar.
- 🔭 **Exploración:** un `demo/` terminado; predices, ejecutas y comparas.
- 💭 **Concepto:** lees, luego respondes la autoevaluación.
- 🏗️ **Proyecto:** al final de cada bloque; lo construyes desde `BRIEF.md` y lo comparas con `reference/`, o revisas la referencia con `REVIEW.md`.

Cada lab presenta primero la idea, comparada con lo que ya conoces de otro lenguaje, y después el Rust que la escribe. Cada uno trae una trampa típica, provoca a propósito algún error del compilador para que aprendas a leerlo y cierra con preguntas de entrevista. Los términos del oficio quedan en inglés, con su traducción la primera vez.

## 💬 Feedback
¿Terminaste un lab? Abre un issue **Feedback de lab**: qué fue claro, qué costó, qué cambiarías. Tu feedback mejora ese lab y los siguientes.

## 📖 Leer las guías
Se ven mejor en GitHub o en la vista previa de VS Code (`Ctrl+Shift+V`). En la terminal se ven abiertas las respuestas que GitHub pliega, y PowerShell 5.1 muestra mal las tildes.

---
Construido con [StudyForge](https://github.com/Chamba-Lab/studyforge) por la comunidad [Chamba Lab](https://chambalab.org).
