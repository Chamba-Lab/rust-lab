# Decisiones

Solo las vigentes que alguien podría deshacer sin saber por qué. Si una cambia, se reemplaza su entrada en el mismo commit.

## Stack y versiones
- **Rust 1.100.1 fijado en `rust-toolchain.toml`, no "la estable que tengas":** los mensajes del compilador que citan los labs cambian entre versiones, y rustup instala la versión exacta al primer `cargo` dentro del repositorio. Actualizar es cambiar ese archivo y volver a verificar todo (`AGENTS.md`, "Upgrading the stack").
- **Edición 2024**, la más reciente (desde Rust 1.85); todo paquete la declara en su `Cargo.toml`.
- **Verificado con el toolchain GNU (`x86_64-pc-windows-gnu`) en Windows 11**, porque la máquina de verificación no tiene las Build Tools de Visual Studio. Para la biblioteca estándar el comportamiento y los mensajes son los mismos; `SETUP.md` indica al aprendiz el camino oficial (MSVC), que no se verificó en esta máquina. Un lab que enlace código nativo se verifica también en MSVC.
- **Sin dependencias externas hasta el 6.1**, dueño de agregarlas y auditarlas (`cargo audit`). Por eso no hay workflow de auditoría todavía: se agrega con la primera dependencia.

## Estructura de los labs
- **`independent`: cada variante es un paquete de Cargo propio**, sin *workspace*. Un *workspace* compartiría `target/` y versiones, pero un starter que no compila rompería la compilación de todos los labs, y cada lab tiene que abrirse y correr solo.
- **El paquete cambia de nombre por variante (`rust-lab-1-2-starter`) y la biblioteca no (`[lib] name = "variables"`)**: así `tests/tasks.rs` es idéntico en `starter/` y `solution/`, y dos variantes abiertas en el mismo editor no chocan.
- **`Cargo.lock` se sube** en cada variante: sin dependencias no cambia nada, y con ellas fija las versiones para todos (lo recomendado en programas).
- **`cargo test` no escribe reportes JUnit en Rust estable**, así que `tools/verify.py` solo ve el código de salida: un starter que no compila también se ve "rojo". El CI corre además `cargo test --no-run` en cada `starter/`, y quien construye un lab lo corre antes de marcarlo `built`.
- **El starter lleva `#![allow(unused_variables)]`**: con cuerpos `todo!()` el compilador avisa por cada parámetro (8 avisos en el 1.2) y tapa los fallos de las pruebas. El comentario le pide al aprendiz borrarlo al terminar.

## Contenido de los labs
- **Las firmas vienen dadas hasta el 1.3**, dueño de las funciones; el 1.2 solo da la regla "la última línea sin `;` es lo que se devuelve", con un ejemplo.
- **En el 1.3 el aprendiz escribe una función entera, `tax`, privada y sin prueba propia**: `tests/tasks.rs` no puede llamar a una función que el starter no tiene sin que el starter deje de compilar. Las pruebas la revisan a través de `total_with_tax` y `cash_total`, que la usan.
- **El 1.1 usa una criba de Eratóstenes** para mostrar `dev` contra `release`: con división por tentativa la diferencia medida fue de solo un 15 %, con la criba unas 10 veces. No la cambies por otro cálculo sin medir.
- **Los Conceptos del 1.2 no dicen** que la división entera descarta el resto, que un `u8` desborda con `panic` en `dev` ni que `as` corta los decimales: son las tres predicciones, y ✔️ las explica.
- **El 1.2 cita el desborde en `release` (160 en vez de 4000)** para que el aprendiz vea que el modo de compilación cambia el resultado; las operaciones `checked_*` son del 3.5, cuando ya existe `Option`.
