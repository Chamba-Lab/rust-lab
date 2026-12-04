# 🏗️ 2.P · Proyecto: contador de palabras

| ⏱️ Duración | 🧪 Tipo | 🧱 Bloque | 🛠️ Stack |
|---|---|---|---|
| 3–5 h construyendo / 1 h revisando | 🏗️ `project` | Bloque 2 · Ownership y préstamos | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Escribir desde cero una biblioteca que solo toma prestado lo que lee y no copia nada que no necesite.
- Devolver una porción del texto recibido en vez de un `String` nuevo.
- Medir texto en caracteres y no en bytes, con datos reales: tildes, espacios de más y saltos de línea de Windows.
- **La pregunta del dominio:** ¿cuenta el analizador lo mismo que una persona, aunque el texto tenga tildes, espacios de más y saltos de línea de Windows?

## 📍 Dónde correr los comandos
Todo se corre desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd labs/02-ownership-and-borrowing/project-word-counter
```

Tu implementación va en una carpeta nueva, `my-words/`, al lado de [`acceptance/`](acceptance/) y [`reference/`](reference/). Créala en tu rama o en tu fork, no en `master`.

## 🛣️ Dos formas de usar este proyecto
| Camino | Qué haces | Tiempo |
|---|---|---|
| 🔨 **Construir y comparar** | Lees [BRIEF.md](BRIEF.md), lo implementas en `my-words/`, corres `acceptance/` contra tu código y luego lees [REVIEW.md](REVIEW.md) | 3–5 h |
| 🔍 **Solo revisar** | Corres `reference/`, la lees guiado por [REVIEW.md](REVIEW.md), la rompes y discutes sus decisiones | 1 h |

Construye si puedes: el bloque 3 da por sabido que eliges solo entre `&str`, `String` y `&mut` en cada firma, y este proyecto es la práctica de esa decisión. Revisar solamente sirve si ya resolviste los labs 2.2 a 2.5 sin trabarte.

### Construir y probar tu implementación
Crea tu paquete con el nombre que pide el contrato:

PowerShell o Bash:

```bash
cargo new --lib my-words --name words
```

Escribe las cinco funciones de [BRIEF.md](BRIEF.md) en `my-words/src/lib.rs`. Para correr las pruebas de aceptación contra tu código:

PowerShell o Bash:

```bash
cd acceptance
cargo test
```

Mientras falte alguna de las cinco funciones, no compila: el error `unresolved imports` lista las que faltan. Si todavía no creaste `my-words/`, Cargo dice `no matching package named words found`. Cuando todo esté bien, las 9 pruebas pasan.

Para probar otra implementación, cambia la ruta `path` de [`acceptance/Cargo.toml`](acceptance/Cargo.toml) por la carpeta de esa implementación. Su paquete tiene que llamarse `words`.

### Correr la referencia
La referencia corre las mismas pruebas de aceptación contra sí misma. Desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd reference
cargo test
```

Las 9 pruebas pasan. Su código está en [`reference/src/lib.rs`](reference/src/lib.rs).

## 👥 Implementaciones de la comunidad
Todavía no hay. Si resuelves el proyecto, comparte el enlace a tu fork o a tu rama en un issue de feedback del lab: se enlazan aquí, no se copian.

## 🔁 Retrospectiva
- ¿Qué diseñaría distinto?
- ¿Qué lab del bloque debería repasar?

Cuéntalo en un issue de feedback del lab.
