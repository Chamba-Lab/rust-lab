# 🏗️ 1.P · Proyecto: calculadora de notas

| ⏱️ Duración | 🧪 Tipo | 🧱 Bloque | 🛠️ Stack |
|---|---|---|---|
| 3–5 h construyendo / 1 h revisando | 🏗️ `project` | Bloque 1 · Primeros pasos | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Escribir desde cero una biblioteca de Rust: crear el paquete, sus firmas y sus cuerpos, sin un starter.
- Combinar en un mismo problema todo lo del bloque: tipos numéricos, funciones, condiciones, bucles, tuplas y arreglos.
- Hacer pasar unas pruebas de aceptación que no escribiste y que no puedes cambiar.
- **La pregunta del dominio:** ¿puede un error de redondeo cambiar si un alumno aprueba el curso?

## 📍 Dónde correr los comandos
Todo se corre desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd labs/01-first-steps/project-grades
```

Tu implementación va en una carpeta nueva, `my-grades/`, al lado de [`acceptance/`](acceptance/) y [`reference/`](reference/). Créala en tu rama o en tu fork, no en `master`.

## 🛣️ Dos formas de usar este proyecto
| Camino | Qué haces | Tiempo |
|---|---|---|
| 🔨 **Construir y comparar** | Lees [BRIEF.md](BRIEF.md), lo implementas en `my-grades/`, corres `acceptance/` contra tu código y luego lees [REVIEW.md](REVIEW.md) | 3–5 h |
| 🔍 **Solo revisar** | Corres `reference/`, la lees guiado por [REVIEW.md](REVIEW.md), la rompes y discutes sus decisiones | 1 h |

Si tienes el tiempo, construye: es la primera vez en el curso que escribes un paquete entero sin un starter, y eso es justo lo que el bloque 2 da por sabido. Revisar solamente sirve para repasar antes de seguir, o si ya resolviste los cinco labs sin trabarte.

### Construir y probar tu implementación
Crea tu paquete con el nombre que pide el contrato:

PowerShell o Bash:

```bash
cargo new --lib my-grades --name grades
```

Escribe las seis funciones de [BRIEF.md](BRIEF.md) en `my-grades/src/lib.rs`. Para correr las pruebas de aceptación contra tu código:

PowerShell o Bash:

```bash
cd acceptance
cargo test
```

Mientras falte alguna de las seis funciones, no compila: el error `unresolved imports` lista las que faltan. Si todavía no creaste `my-grades/`, Cargo dice `no matching package named grades found`. Cuando todo esté bien, las 11 pruebas pasan.

Para probar otra implementación, cambia la ruta `path` de [`acceptance/Cargo.toml`](acceptance/Cargo.toml) por la carpeta de esa implementación. Su paquete tiene que llamarse `grades`.

### Correr la referencia
La referencia corre las mismas pruebas de aceptación contra sí misma. Desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd reference
cargo test
```

Las 11 pruebas pasan. Su código está en [`reference/src/lib.rs`](reference/src/lib.rs).

## 👥 Implementaciones de la comunidad
Todavía no hay. Si resuelves el proyecto, comparte el enlace a tu fork o a tu rama en un issue de feedback del lab: se enlazan aquí, no se copian.

## 🔁 Retrospectiva
- ¿Qué diseñaría distinto?
- ¿Qué lab del bloque debería repasar?

Cuéntalo en un issue de feedback del lab.
