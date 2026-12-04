# 🗺️ Sílabo · Rust desde cero: de los fundamentos a un servicio real

**Meta:** escribir, probar y mantener programas en Rust con seguridad de memoria y concurrencia, hasta un primer servicio web, al nivel que pide un primer trabajo.
**Público:** ya programas en otro lenguaje (funciones, bucles, condicionales en Python, JavaScript o Java) y nunca usaste Rust → puedes escribir programas y servicios en Rust idiomático, entender lo que te dice el compilador y defender tus decisiones en una entrevista.
**Stack:** Rust 1.100.1 estable (fijado en `rust-toolchain.toml`), edición 2024, con Cargo, Clippy y rustfmt. Sin dependencias externas hasta el bloque 6.
**Sesiones:** 1–2 h por lab

**Leyenda**
- Estado: ⬜ `pending` sin construir · 🟨 `built` construido y verificado, esperando a un aprendiz · ✅ `done` resuelto por un aprendiz y con su feedback aplicado
- Tipo de tema: 🎯 `core` el camino · 🔬 `deep-dive` más a fondo · 🔀 `alternative` otra tecnología · ➕ `elective` opcional · 🆕 `modern` pone el camino al día
- Tipo de lab: 🧩 `challenge` starter + solución · 🔭 `exploration` demo guiada · 💭 `concept` sin código · 🏗️ `project` cierra el bloque

## El camino de un vistazo
| Bloque | Al terminar podrás… | Estado |
|---|---|---|
| 1 · Primeros pasos | Escribir y probar programas pequeños en Rust | 🟨 `built` |
| 2 · Ownership y préstamos | Entender quién es dueño de cada dato y prestarlo sin copiarlo | 🟨 `built` |
| 3 · Modelar datos con tipos | Representar un dominio con tus propios tipos y tratar cada caso | 🟨 `built` |
| 4 · Errores, colecciones e iteradores | Manejar fallos sin detener el programa y procesar colecciones de datos | ⬜ `pending` |
| 5 · Traits y genéricos | Escribir código reutilizable sin perder la seguridad de los tipos | ⬜ `pending` |
| 6 · Un programa de verdad | Armar una herramienta de línea de comandos con dependencias, pruebas y buenas prácticas | ⬜ `pending` |
| 7 · Concurrencia y async | Hacer varias cosas a la vez sin carreras de datos, hasta un servicio web | ⬜ `pending` |

El primer hito son los bloques 1 a 4: lo esencial de Rust. En los retos completas funciones en `src/lib.rs`, y las pruebas del lab (`cargo test`) dicen si están bien.

## Bloque 1 · Primeros pasos
Escribir y probar programas pequeños en Rust.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 1.1 | [Qué es Rust y tu primer proyecto](labs/01-first-steps/01-what-is-rust/README.md) | 🎯 `core` | 🔭 `exploration` | Explicar qué problema resuelve Rust, crear y correr un proyecto y leer un error del compilador | 🟨 `built` |
| 1.2 | [Variables y tipos](labs/01-first-steps/02-variables-and-types/README.md) | 🎯 `core` | 🧩 `challenge` | Declarar variables, decidir cuándo cambian y elegir el tipo de cada número; correr las pruebas del curso | 🟨 `built` |
| 1.3 | [Funciones y expresiones](labs/01-first-steps/03-functions-and-expressions/README.md) | 🎯 `core` | 🧩 `challenge` | Escribir funciones que devuelven valores y entender por qué un punto y coma cambia el resultado | 🟨 `built` |
| 1.4 | [Control de flujo](labs/01-first-steps/04-control-flow/README.md) | 🎯 `core` | 🧩 `challenge` | Tomar decisiones y repetir pasos sobre rangos de números | 🟨 `built` |
| 1.5 | [Tuplas y arreglos](labs/01-first-steps/05-tuples-and-arrays/README.md) | 🎯 `core` | 🧩 `challenge` | Agrupar varios valores y recorrerlos sin salirte de sus límites | 🟨 `built` |
| 1.P | [Proyecto: calculadora de notas](labs/01-first-steps/project-grades/README.md) | 🎯 `core` | 🏗️ `project` | Calcular desde cero promedios, notas finales y estadísticas de un curso, con todo lo del bloque 1 | 🟨 `built` |

## Bloque 2 · Ownership y préstamos
Entender quién es dueño de cada dato y prestarlo sin copiarlo.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 2.1 | [La memoria de un programa](labs/02-ownership-and-borrowing/01-program-memory/README.md) | 🎯 `core` | 💭 `concept` | Explicar dónde vive cada dato mientras el programa corre y quién lo libera | 🟨 `built` |
| 2.2 | [Ownership](labs/02-ownership-and-borrowing/02-ownership/README.md) | 🎯 `core` | 🧩 `challenge` | Predecir cuándo un valor se mueve, cuándo se copia y cuándo deja de existir | 🟨 `built` |
| 2.3 | [Referencias y préstamos](labs/02-ownership-and-borrowing/03-references/README.md) | 🎯 `core` | 🧩 `challenge` | Prestar un dato a una función sin perderlo | 🟨 `built` |
| 2.4 | [Préstamos que modifican](labs/02-ownership-and-borrowing/04-mutable-references/README.md) | 🎯 `core` | 🧩 `challenge` | Cambiar un dato prestado y entender por qué Rust permite un solo préstamo así a la vez | 🟨 `built` |
| 2.5 | [Textos y porciones](labs/02-ownership-and-borrowing/05-strings-and-slices/README.md) | 🎯 `core` | 🧩 `challenge` | Trabajar con textos y con partes de un texto o de un arreglo sin copiarlos | 🟨 `built` |
| 2.P | [Proyecto: contador de palabras](labs/02-ownership-and-borrowing/project-word-counter/README.md) | 🎯 `core` | 🏗️ `project` | Analizar un texto desde cero (palabras, líneas, la palabra más larga) sin copias innecesarias | 🟨 `built` |

## Bloque 3 · Modelar datos con tipos
Representar un dominio con tus propios tipos y tratar cada caso.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 3.1 | [Structs](labs/03-modeling-with-types/01-structs/README.md) | 🎯 `core` | 🧩 `challenge` | Agrupar datos relacionados en un tipo propio con nombre | 🟨 `built` |
| 3.2 | [Métodos](labs/03-modeling-with-types/02-methods/README.md) | 🎯 `core` | 🧩 `challenge` | Darle comportamiento a tus tipos y elegir cómo recibe cada método a su dueño | 🟨 `built` |
| 3.3 | [Enums](labs/03-modeling-with-types/03-enums/README.md) | 🎯 `core` | 🧩 `challenge` | Representar un valor que puede ser una de varias formas, cada una con sus datos | 🟨 `built` |
| 3.4 | [`match` y patrones](labs/03-modeling-with-types/04-match-and-patterns/README.md) | 🎯 `core` | 🧩 `challenge` | Tratar cada caso posible sin olvidarte de ninguno | 🟨 `built` |
| 3.5 | [Valores que pueden faltar](labs/03-modeling-with-types/05-missing-values/README.md) | 🎯 `core` | 🧩 `challenge` | Representar la ausencia de un valor sin `null` y operar con números sin desbordes | 🟨 `built` |
| 3.6 | [Módulos y visibilidad](labs/03-modeling-with-types/06-modules-and-visibility/README.md) | 🎯 `core` | 🧩 `challenge` | Repartir el código en módulos y decidir qué se ve desde fuera | 🟨 `built` |
| 3.P | [Proyecto: inventario de una tienda](labs/03-modeling-with-types/project-store-inventory/README.md) | 🎯 `core` | 🏗️ `project` | Modelar desde cero productos, existencias y movimientos de una tienda con tipos que no admiten estados inválidos | 🟨 `built` |

## Bloque 4 · Errores, colecciones e iteradores
Manejar fallos sin detener el programa y procesar colecciones de datos.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 4.1 | Errores recuperables | 🎯 `core` | 🧩 `challenge` | Decidir cuándo un fallo detiene el programa y cuándo se devuelve para que alguien lo trate | ⬜ `pending` |
| 4.2 | Propagar errores | 🎯 `core` | 🧩 `challenge` | Pasar un error hacia arriba en una línea y definir tus propios tipos de error | ⬜ `pending` |
| 4.3 | Vectores | 🎯 `core` | 🧩 `challenge` | Guardar una lista que crece y recorrerla, leerla y cambiarla con seguridad | ⬜ `pending` |
| 4.4 | Mapas | 🎯 `core` | 🧩 `challenge` | Contar, agrupar y buscar datos por clave | ⬜ `pending` |
| 4.5 | Closures e iteradores | 🎯 `core` | 🧩 `challenge` | Transformar, filtrar y resumir colecciones encadenando pasos | ⬜ `pending` |
| 4.P | Proyecto: analizador de logs | 🎯 `core` | 🏗️ `project` | Leer desde cero un archivo de logs, descartar líneas inválidas sin detenerse y resumir lo que pasó | ⬜ `pending` |

## Bloque 5 · Traits y genéricos
Escribir código reutilizable sin perder la seguridad de los tipos.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 5.1 | Traits | 🎯 `core` | 🧩 `challenge` | Definir un comportamiento común que varios tipos implementan | ⬜ `pending` |
| 5.2 | Genéricos | 🎯 `core` | 🧩 `challenge` | Escribir una función o un tipo que sirva para muchos tipos, con las condiciones justas | ⬜ `pending` |
| 5.3 | Lifetimes | 🎯 `core` | 🧩 `challenge` | Leer y escribir las anotaciones que dicen cuánto vive un préstamo | ⬜ `pending` |
| 5.4 | Objetos de trait | 🎯 `core` | 🧩 `challenge` | Guardar juntos valores de tipos distintos que comparten un comportamiento | ⬜ `pending` |
| 5.5 | Punteros inteligentes | 🔬 `deep-dive` | 🧩 `challenge` | Compartir datos entre varios dueños y cambiarlos cuando las reglas normales no alcanzan | ⬜ `pending` |
| 5.P | Proyecto: motor de descuentos | 🎯 `core` | 🏗️ `project` | Diseñar desde cero reglas de descuento intercambiables que se combinan sin tocar el código existente | ⬜ `pending` |

## Bloque 6 · Un programa de verdad
Armar una herramienta de línea de comandos con dependencias, pruebas y buenas prácticas.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 6.1 | Paquetes y dependencias | 🎯 `core` | 🔭 `exploration` | Agregar una biblioteca, entender cómo Cargo elige su versión y revisar que no tenga vulnerabilidades | ⬜ `pending` |
| 6.2 | Pruebas a fondo | 🎯 `core` | 🧩 `challenge` | Escribir pruebas unitarias, de integración y ejemplos en la documentación que también se prueban | ⬜ `pending` |
| 6.3 | Leer y escribir JSON | 🎯 `core` | 🧩 `challenge` | Convertir tus tipos a JSON y de vuelta, y tratar los datos mal formados | ⬜ `pending` |
| 6.4 | Una herramienta de línea de comandos | 🎯 `core` | 🧩 `challenge` | Recibir argumentos y opciones con ayuda automática y errores claros | ⬜ `pending` |
| 6.5 | Clippy y rustfmt | 🎯 `core` | 🔭 `exploration` | Dejar el código con el estilo y las prácticas que espera un equipo de Rust | ⬜ `pending` |
| 6.P | Proyecto: gestor de tareas | 🎯 `core` | 🏗️ `project` | Construir desde cero una herramienta de línea de comandos que guarda tareas en JSON, probada de punta a punta | ⬜ `pending` |

## Bloque 7 · Concurrencia y async
Hacer varias cosas a la vez sin carreras de datos, hasta un servicio web.

| ID | Tema | Tipo de tema | Tipo de lab | Podrás… | Estado |
|---|---|---|---|---|---|
| 7.1 | Hilos | 🎯 `core` | 🧩 `challenge` | Repartir trabajo en varios hilos y juntar sus resultados | ⬜ `pending` |
| 7.2 | Canales | 🎯 `core` | 🧩 `challenge` | Pasar mensajes entre hilos en vez de compartir memoria | ⬜ `pending` |
| 7.3 | Estado compartido | 🎯 `core` | 🧩 `challenge` | Compartir datos entre hilos sin carreras y explicar por qué Rust lo exige al compilar | ⬜ `pending` |
| 7.4 | Programación async | 🎯 `core` 🆕 `modern` | 🔭 `exploration` | Esperar muchas operaciones lentas a la vez sin un hilo por cada una | ⬜ `pending` |
| 7.5 | Un servicio web | 🎯 `core` | 🧩 `challenge` | Exponer rutas HTTP que reciben y devuelven JSON, con sus errores | ⬜ `pending` |
| 7.P | Proyecto: API de reservas | 🎯 `core` | 🏗️ `project` | Construir desde cero una API HTTP que acepta reservas concurrentes sin que dos se pisen | ⬜ `pending` |

## Reglas de diseño
- **Primero la idea, después el Rust que la escribe**, y siempre comparando con lo que ya sabes de otro lenguaje: el público ya programa.
- **El compilador es parte del curso.** Cada lab hace que aparezca al menos un error del compilador a propósito y enseña a leerlo.
- **Sin dependencias externas hasta el 6.1**, dueño de agregar bibliotecas. Hasta entonces, solo la biblioteca estándar.
- **En los retos el aprendiz completa funciones de `src/lib.rs`**; las pruebas viven en `tests/tasks.rs` y no se editan. Las firmas vienen dadas hasta el 1.3, dueño de las funciones.
- **Los desbordes son del 1.2; las operaciones `checked_*` del 3.5**, cuando ya existe `Option`.

## Mapa de construcción
| ID | Owns | Builds on | Starts from |
|---|---|---|---|
| 1.1 | Qué es Rust, compilador y ejecutable, Cargo (`run`, `build`, `check`, `new`), `Cargo.toml`, edición, perfiles `dev`/`release`, leer un error | — | Paquete terminado (`demo/`) |
| 1.2 | `let`, `mut`, *shadowing*, tipos escalares, inferencia, `as`, `round`, desborde, `todo!()`, `cargo test` y leer un fallo | 1.1 | Biblioteca con firmas dadas |
| 1.3 | `fn`, parámetros y retorno, expresiones contra sentencias, bloques como expresión, `return` | 1.2 | Biblioteca con firmas dadas |
| 1.4 | `if` como expresión, `loop` con valor, `while`, `for` y rangos (`..`, `..=`), etiquetas de bucle | 1.3 | Biblioteca con firmas dadas |
| 1.5 | Tuplas, desestructurar, arreglos, indexar y su `panic`, `.len()`, recorrer con `for` | 1.4 | Biblioteca con firmas dadas |
| 1.P | — | 1.1–1.5 | Desde cero |
| 2.1 | Stack y heap, liberar memoria sin recolector, `drop` | 1.5 | — |
| 2.2 | Ownership, *move*, `Copy`, `Clone`, alcance | 2.1 | Biblioteca con firmas dadas |
| 2.3 | `&T`, préstamo inmutable, referencias colgantes | 2.2 | Biblioteca con firmas dadas |
| 2.4 | `&mut T`, regla de un préstamo mutable, *borrow checker* | 2.3 | Biblioteca con firmas dadas |
| 2.5 | `String` contra `&str`, *slices*, UTF-8 y por qué no se indexa un texto | 2.4 | Biblioteca con firmas dadas |
| 2.P | — | 2.1–2.5 | Desde cero |
| 3.1 | `struct`, campos, instancias, structs de tupla, `#[derive(Debug)]` | 2.5 | Biblioteca con firmas dadas |
| 3.2 | `impl`, `self`, `&self`, `&mut self`, funciones asociadas (`new`) | 3.1 | Biblioteca con firmas dadas |
| 3.3 | `enum` con datos, modelar estados | 3.2 | Biblioteca con firmas dadas |
| 3.4 | `match` exhaustivo, patrones, guardas, `if let` | 3.3 | Biblioteca con firmas dadas |
| 3.5 | `Option`, `let else`, `checked_*` | 3.4 | Biblioteca con firmas dadas |
| 3.6 | `mod`, `pub`, `use`, archivos de módulos | 3.5 | Biblioteca con varios módulos |
| 3.P | — | 3.1–3.6 | Desde cero |
| 4.1 | `Result`, `panic!` contra `Result`, `unwrap`, `expect` | 3.6 | Biblioteca con firmas dadas |
| 4.2 | Operador `?`, tipos de error propios, `From` para errores | 4.1 | Biblioteca con firmas dadas |
| 4.3 | `Vec`, `push`, `get` contra índice, recorrer con `&`/`&mut` | 4.2 | Biblioteca con firmas dadas |
| 4.4 | `HashMap`, API `entry` | 4.3 | Biblioteca con firmas dadas |
| 4.5 | Closures, `Iterator`, `map`, `filter`, `fold`, `collect` | 4.4 | Biblioteca con firmas dadas |
| 4.P | — | 4.1–4.5 | Desde cero |
| 5.1 | `trait`, implementar un trait, métodos por defecto, traits de la biblioteca estándar (`Display`) | 4.5 | Biblioteca con firmas dadas |
| 5.2 | Genéricos, *trait bounds*, `where` | 5.1 | Biblioteca con firmas dadas |
| 5.3 | Anotaciones de lifetime, elisión | 5.2 | Biblioteca con firmas dadas |
| 5.4 | `dyn Trait`, `Box<dyn Trait>`, despacho dinámico contra estático | 5.3 | Biblioteca con firmas dadas |
| 5.5 | `Box`, `Rc`, `RefCell` | 5.4 | Biblioteca con firmas dadas |
| 5.P | — | 5.1–5.5 | Desde cero |
| 6.1 | Dependencias, SemVer en Cargo, `Cargo.lock`, `cargo audit` | 5.5 | Paquete terminado (`demo/`) |
| 6.2 | `#[cfg(test)]`, pruebas de integración, *doc tests* | 6.1 | Biblioteca con firmas dadas |
| 6.3 | `serde`, `serde_json`, `derive` | 6.2 | Biblioteca con firmas dadas |
| 6.4 | `clap` con `derive`, código de salida | 6.3 | Binario mínimo |
| 6.5 | `cargo clippy`, `cargo fmt`, lints en CI | 6.4 | Paquete terminado (`demo/`) |
| 6.P | — | 6.1–6.5 | Desde cero |
| 7.1 | `std::thread`, `spawn`, `join`, `move` en closures, hilos con alcance | 6.5 | Biblioteca con firmas dadas |
| 7.2 | `mpsc`, emisor y receptor | 7.1 | Biblioteca con firmas dadas |
| 7.3 | `Arc`, `Mutex`, `Send` y `Sync` | 7.2 | Biblioteca con firmas dadas |
| 7.4 | `async`/`await`, futures, Tokio, closures async | 7.3 | Paquete terminado (`demo/`) |
| 7.5 | `axum`: rutas, extractores, JSON, errores HTTP | 7.4 | Servicio mínimo |
| 7.P | — | 7.1–7.5 | Desde cero |

## Notas para los siguientes labs
- **Copia la forma del 1.2**: `Cargo.toml` con `[lib] name` igual en `starter/` y `solution/` (el paquete cambia de nombre por variante), `tests/tasks.rs` idéntico en las dos variantes, `#![allow(unused_variables)]` solo en el starter, con su comentario, y `#[track_caller]` en los helpers de aserción para que el fallo apunte a la línea de la prueba.
- **Los proyectos copian la forma del 1.P**: `acceptance/` es un paquete con la biblioteca bajo prueba en `[dev-dependencies]` (por defecto `../my-<dominio>`), y `reference/tests/acceptance.rs` incluye el mismo archivo de pruebas con `#[path]`, así `tools/verify.py` lo corre contra la referencia sin copiarlo.
- **Lo que el bloque 1 ya enseñó y el 2 puede usar sin presentarlo**: `fn`, `pub`, `->`, el tipo unidad `()`, bloques y `if` como expresiones, `return`, `for`/`while`/`loop`, rangos, `+=`, tuplas, arreglos `[T; N]`, `usize`, `.len()` y el *panic* por índice. `const` solo apareció en las pruebas y en el `BRIEF.md` del 1.P: si un lab lo necesita, lo presenta.
- **El dinero va en céntimos con enteros** desde el 1.3 (`u32`). Los labs siguientes mantienen la convención cuando hablan de soles.
- **El 2.2 presentó una API mínima de `String`**: `String::from`, `String::new`, `.len()` (bytes; «en un texto sin tildes, el número de letras»), `.is_empty()`, `.push_str`, `format!` y `==` contra un literal. Evitó a propósito todo `&`: los préstamos son del 2.3, que puede abrir con el `borrow of moved value` de la tarea 3 del 2.2 y con su 💼 («una función casi siempre solo necesita mirar»). Las tildes y `.len()` en bytes quedan para el 2.5.
- **El 2.3 enseñó `&T`, `*` para seguir una referencia (y que los métodos la siguen solos), recorrer un arreglo prestado y la referencia colgante (`E0515`).** Usó `&String` en los parámetros y dejó a propósito el aviso de Clippy `ptr_arg` («writing &String instead of &str»), explicado en su 💼: el 2.5 lo resuelve con `&str`. El 2.4 puede abrir con «¿y si quiero cambiar lo que me prestaron?»: el 2.3 dijo que eso no se puede con `&`, sin mostrar el error.
- **El 2.4 enseñó `&mut T`, `*r = …`, `for x in &mut arreglo`, la regla «muchos `&` o un solo `&mut`» (`E0499`, `E0502`, `E0596`) y que un préstamo dura hasta su último uso.** También pasó un `&String` a `push_str` sin explicar la conversión: el 2.5, dueño de `&str`, puede cerrar ese cabo y quitar los avisos `ptr_arg` que dejaron el 2.3 y el 2.4. Ningún lab mostró todavía tildes en un `.len()`: los títulos del 2.3 se escribieron sin tildes a propósito.
- **El 2.5 enseñó `&[T]`, `&str` (y que `&String` se convierte solo), `.to_string()`, `.chars()`, `push`, `as_bytes()`, `b' '` y por qué `.len()` cuenta bytes.** Desde aquí las firmas usan `&str` y `&[T]`, no `&String` ni `&[T; N]`. El 2.P puede recibir listas de cualquier largo: es la deuda que el `REVIEW.md` del 1.P dejó anotada. Sigue sin haber `Vec` (4.3), `Option` (3.5) ni iteradores encadenados (4.5): `for` sobre `.chars()` o sobre una porción es lo permitido.
- **El 2.P presentó, solo en su `BRIEF.md`, `split_whitespace()`, `lines()` y los escapes `\n`, `\t` y `\r`.** El bloque 3 puede usarlos en ejemplos; un lab que los necesite en una tarea los presenta en Conceptos.
- **Los labs del bloque 3 viven en `labs/03-modeling-with-types/`.**
- **El 3.1 enseñó `struct`, instancias, la forma corta, `..otra` y el *partial move*, *structs* de tupla, `#[derive(Debug, PartialEq)]`, `{:?}` y `{:#?}`, campos `pub` (sin explicar la visibilidad: 3.6) y `div_ceil`.** Todavía no hay `impl`: el 3.2 puede abrir convirtiendo `shipping_price(&parcel)` en `parcel.shipping_price()`. El 💼 anunció el *newtype* para el 3.P.
- **El 3.2 enseñó `impl`, métodos con `&self`, `&mut self` y `self`, funciones asociadas, `Self`, `Self::f(…)`, campos privados (sin módulos: «lo que no es `pub` solo se usa dentro de su módulo, que por ahora es el archivo») y `const` en una biblioteca.** El starter usa `#![allow(unused_variables, dead_code)]`: con campos privados y una función privada sin usar, `dead_code` también avisa. Clippy pide `Default` para un `new()` sin parámetros; los labs dan a `new` al menos un parámetro hasta el bloque 5.
- **El 3.3 enseñó `enum` con variantes sin datos, con campos y de tupla, `match` como expresión, patrones que extraen datos, `{ .. }` y `(..)`, `match self` y el aviso `unused variable` en un patrón.** Mostró `E0004` una vez (tarea 4) y dejó para el 3.4: `_`, `|` para juntar ramas («el 3.4 muestra cómo juntar las ramas que dan lo mismo»: `is_finished` es el ejemplo natural), guardas, `if let`, patrones anidados y el detalle de la exhaustividad. Su 💼 recomienda evitar `_ =>` sobre enums propios: el 3.4 debe mostrar ese costo.
- **El 3.4 enseñó `|`, `_`, valores y rangos `a..=b` en patrones, patrones anidados en variantes, `match` sobre tuplas, guardas (y que no cuentan para la exhaustividad), `if let`, `matches!`, `unreachable pattern`, y a seguir la sugerencia de `cargo clippy`.** Presentó `&'static str` como «texto entre comillas guardado en el programa» y dejó el `'static` para el 5.3. No usó `@`, `let else` ni las cadenas `if let … && …`: `let else` es del 3.5.
- **El 3.5 enseñó `Option<T>` (`Some`, `None`), `match`/`if let` sobre él, `let else`, `?` con `Option` (porque Clippy lo pide al ver un `let else` que devuelve `None`), `unwrap`, `unwrap_or`, `is_some`/`is_none` (solo en Conceptos) y `checked_add`/`sub`/`mul`/`div`.** Cerró la deuda del 21 del 1.P. El bloque 4 puede presentar `Result` diciendo que `?` «funciona igual». Su solución deja a propósito el aviso de Clippy `manual implementation of Iterator::find` (`for` que devuelve `Some(x)`), explicado en su 💼: las *closures* son del 4.5.
- **El 3.6 enseñó `mod` en línea y en archivo (`src/x.rs`), rutas `crate::`, `super::` y relativas, `use`, privado por defecto (lo ven el módulo y sus hijos), `pub(crate)`, campos privados entre módulos, `pub use` para la entrada de la biblioteca, que `tests/` es otro *crate*, `{:02}` en `format!` y `cargo test --test <nombre>`.** Es el primer lab con varios archivos en `src/`: `tools/verify.py` no necesitó cambios. Mencionó `#[cfg(test)] mod tests` solo para anunciar el 6.2.
- **El 3.P modela un solo producto** (sin `Vec`), con el *newtype* `Cents`, `Movement` como `enum`, `Stock` sin campos públicos, `Option` como campo, `i64` para la ganancia y «calcular en un `Option` con `?`, después cambiar». Su `BRIEF.md` deja para el bloque 4: varios productos (`Vec`/`HashMap`), el motivo del rechazo (`Result` con un `enum` de errores) y las devoluciones. El 4.P o un lab del bloque 4 puede retomar este inventario.
- **Los labs del bloque 4 viven en `labs/04-errors-and-collections/` (nombre propuesto).** `unwrap` y `?` ya se vieron con `Option` (3.5): el 4.1 y el 4.2 los extienden a `Result` en vez de presentarlos de cero.
- **Los labs del bloque 2 viven en `labs/02-ownership-and-borrowing/`.**
- **El 1.5 dejó `cargo clippy` con un aviso (`needless_range_loop`)** en su solución, a propósito: el índice es el tema, y su 💼 lo explica. Los iteradores del 4.5 lo resuelven.
