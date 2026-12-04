# 🏗️ 3.P · Proyecto: inventario de una tienda

| ⏱️ Duración | 🧪 Tipo | 🧱 Bloque | 🛠️ Stack |
|---|---|---|---|
| 4–6 h construyendo / 1 h revisando | 🏗️ `project` | Bloque 3 · Modelar datos con tipos | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Modelar un dominio desde cero con *structs*, `enum`, `Option` y un *newtype*, y elegir cada tipo por los estados que impide.
- Proteger una regla («las existencias nunca bajan de 0») con campos privados y un solo método que las cambia.
- Rechazar un movimiento imposible sin dejar nada a medias y sin que ninguna cuenta detenga el programa.
- Repartir la biblioteca en módulos y ofrecer una entrada limpia con `pub use`.
- **La pregunta del dominio:** ¿puede el inventario quedar en un estado imposible (existencias negativas, unidades sumadas a soles, una venta a medias) por más que alguien use mal la biblioteca?

## 📍 Dónde correr los comandos
Todo se corre desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/project-store-inventory
```

Tu implementación va en una carpeta nueva, `my-stock/`, al lado de [`acceptance/`](acceptance/) y [`reference/`](reference/). Créala en tu rama o en tu fork, no en `master`.

## 🛣️ Dos formas de usar este proyecto
| Camino | Qué haces | Tiempo |
|---|---|---|
| 🔨 **Construir y comparar** | Lees [BRIEF.md](BRIEF.md), lo implementas en `my-stock/`, corres `acceptance/` contra tu código y luego lees [REVIEW.md](REVIEW.md) | 4–6 h |
| 🔍 **Solo revisar** | Corres `reference/`, la lees guiado por [REVIEW.md](REVIEW.md), la rompes y discutes sus decisiones | 1 h |

Construye si puedes: el bloque 4 da por sabido que modelas con tipos sin que te lo pidan, y aquí es donde lo practicas sin firmas dadas. Revisar solamente sirve si ya resolviste los labs 3.1 a 3.6 sin trabarte.

### Construir y probar tu implementación
Crea tu paquete con el nombre que pide el contrato:

PowerShell o Bash:

```bash
cargo new --lib my-stock --name stock
```

Escribe los tipos y las funciones de [BRIEF.md](BRIEF.md) en `my-stock/src/`, en los módulos que elijas. Para correr las pruebas de aceptación contra tu código:

PowerShell o Bash:

```bash
cd acceptance
cargo test
```

Mientras falte algún nombre del contrato en la raíz de tu biblioteca, no compila: el error `unresolved imports` lista los que faltan. Si todavía no creaste `my-stock/`, Cargo dice `no matching package named stock found`. Cuando todo esté bien, las 10 pruebas pasan.

Para probar otra implementación, cambia la ruta `path` de [`acceptance/Cargo.toml`](acceptance/Cargo.toml) por la carpeta de esa implementación. Su paquete tiene que llamarse `stock`.

### Correr la referencia
La referencia corre las mismas pruebas de aceptación contra sí misma. Desde la carpeta del proyecto:

PowerShell o Bash:

```bash
cd reference
cargo test
```

Las 10 pruebas pasan. Su código está en [`reference/src/`](reference/src/).

## 👥 Implementaciones de la comunidad
Todavía no hay. Si resuelves el proyecto, comparte el enlace a tu fork o a tu rama en un issue de feedback del lab: se enlazan aquí, no se copian.

## 🔁 Retrospectiva
- ¿Qué diseñaría distinto?
- ¿Qué lab del bloque debería repasar?

Cuéntalo en un issue de feedback del lab.
