# 🔍 Revisión · Proyecto: inventario de una tienda

## Orden de lectura
1. [`BRIEF.md`](BRIEF.md): sobre todo la tabla del dominio y la fila «Movimiento imposible».
2. [`reference/src/lib.rs`](reference/src/lib.rs): la entrada, con tres módulos privados y tres `pub use`.
3. [`reference/src/money.rs`](reference/src/money.rs) y [`reference/src/movement.rs`](reference/src/movement.rs): los tipos, que casi no tienen código.
4. [`reference/src/stock.rs`](reference/src/stock.rs): primero `apply`, después las funciones privadas que calculan sin cambiar nada (`purchase_result`, `sale_result`).
5. [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs): fíjate en `snapshot`, que compara el producto entero de una vez.

## Decisiones y por qué
| Decisión | Por qué | Lo enseñó |
|---|---|---|
| `Cents(pub u32)` en vez de `u32` para el dinero | `Purchase { units: 300, unit_cost: Cents(20) }` se lee bien; con dos `u32`, cambiar el orden compila y compra 300 unidades a 20 céntimos sin que nadie lo note. Con `Cents`, el error es de tipos | Lab 3.1 (💼, *newtype*) |
| `Movement` es un `enum`, y cada variante lleva solo sus datos | Una pérdida no tiene precio: con un *struct* con todos los campos, habría que inventar un precio para ella | Lab 3.3 |
| `Stock` no tiene campos públicos | La única puerta para cambiar las existencias es `apply`, que revisa las reglas. Nadie puede escribir `rice.units = -3`, ni siquiera `rice.units = 0` sin pasar por una pérdida | Labs 3.2 y 3.6 |
| Los módulos son privados y la raíz hace `pub use` | Quien usa la biblioteca escribe `stock::Stock`; el orden interno de los archivos puede cambiar sin romperlo | Lab 3.6 |
| Calcular todo en una función que devuelve `Option` y después cambiar los campos | `purchase_result` y `sale_result` usan `?` en cada cuenta: si una falla, salen con `None` antes de tocar nada. Solo con un `Some` se cambian los campos, todos juntos | Labs 3.5 y 3.6 |
| Los campos privados guardan el dinero como `u32`, y los métodos lo devuelven como `Cents` | `checked_add` y `checked_mul` son métodos de `u32`: guardarlo así evita un `.0` en cada cuenta. La regla del *newtype* protege a quien usa la biblioteca, y dentro de `stock.rs` la conversión ocurre solo en los métodos que leen | Labs 3.1 y 3.6 |
| `last_sale_price: Option<u32>` | Antes de la primera venta no hay precio: `None` lo dice sin inventar un 0, que sería un precio posible | Lab 3.5 |
| `status` con `0`, una guarda y un nombre, sin `_` | Las tres ramas cubren todos los `u32`; un nombre en la última rama la vuelve exhaustiva y le da el valor a `Available { units }` | Lab 3.4 |
| `profit` devuelve `i64` | La resta puede ser negativa, y todo `u32` cabe en un `i64`, así que `as i64` no pierde nada | `BRIEF.md` (Lo nuevo), lab 1.2 |

## Trampas encontradas al construirla
- **Una prueba que no veía el estado a medias.** La primera versión de `selling_more_than_the_stock_changes_nothing` rechazaba una venta al mismo precio que la venta anterior. Una implementación que guardara el precio **antes** de revisar las unidades habría pasado igual, porque el precio «nuevo» era el mismo; se notó al escribir la tabla de mutaciones, antes de correrla. El precio de la venta rechazada ahora es 999, y la mutación 2 de la tabla de abajo lo detecta.
- **Desbordes que las pruebas no veían.** La primera versión de las pruebas solo probaba el desborde de una compra. La revisión independiente del bloque cambió la venta y el acumulado de compras a cuentas sin `checked_*`, y las 10 pruebas pasaron igual. Ahora `numbers_too_large_are_rejected` cubre los tres casos (mutaciones 8 y 9).
- **Las cuentas que no caben.** 3 000 000 000 unidades caben en un `u32` (hasta 4 294 967 295), pero su costo a 2 céntimos no. Con `units * unit_cost`, la prueba se detiene con `attempt to multiply with overflow` en vez de rechazar la compra.
- **Clippy y `new` sin parámetros.** El 3.2 lo avisó: `Stock::new` recibe el nombre y el nivel de reposición, así que no hace falta `Default`.

## 🔨 Rómpelo tú mismo
Cambia una sola cosa en una copia de la carpeta del proyecto, corre `cargo test` en `reference/` y compara con el fallo real de abajo. Todos los cambios son en `reference/src/stock.rs`.

| # | Cambio | Prueba que se pone en rojo | Fallo real |
|---|---|---|---|
| 1 | En `sale_result`, `self.units - units` en vez de `checked_sub` | `selling_more_than_the_stock_changes_nothing` y `a_day_of_movements_counts_the_rejected_ones` | `attempt to subtract with overflow` |
| 2 | En `sell`, guardar `last_sale_price` en la primera línea, antes de revisar nada | `selling_more_than_the_stock_changes_nothing` y `zero_units_is_not_a_movement` | `left: (2, Cents(900), Cents(450), Some(Cents(999)))`, `right: (… Some(Cents(450)))` |
| 3 | En `purchase_result`, quitar la revisión de cero unidades | `zero_units_is_not_a_movement` | `assertion failed: !rice.apply(&purchase(0, 300))` |
| 4 | En `status`, `<` en vez de `<=` | `status_follows_the_reorder_level` | `left: Available { units: 5 }, right: Low { units: 5 }` |
| 5 | `profit` como `(self.revenue - self.spent) as i64` | `profit_can_be_negative` | `attempt to subtract with overflow` |
| 6 | En `purchase_result`, `units * unit_cost` sin `checked_mul` | `numbers_too_large_are_rejected` | `attempt to multiply with overflow` |
| 7 | En `apply_all`, devolver en el primer rechazo | `a_day_of_movements_counts_the_rejected_ones` | `left: 1, right: 2` |
| 8 | En `sale_result`, `self.revenue + units * unit_price` sin `checked_*` | `numbers_too_large_are_rejected` | `attempt to multiply with overflow` |
| 9 | En `purchase_result`, `self.spent + units.checked_mul(unit_cost)?` sin `checked_add` | `numbers_too_large_are_rejected` | `attempt to add with overflow` |

## Lo que falta a propósito
- **Muchos productos.** Una tienda tiene cientos; guardarlos y buscarlos por código necesita `Vec` y `HashMap` (bloque 4).
- **El motivo del rechazo.** `false` no distingue «no hay unidades» de «cero unidades». Con `Result` y un `enum` de errores (bloque 4), `apply` diría cuál.
- **Unidades con su propio *newtype*.** `units` sigue siendo un `u32`: nada impide pasar un nivel de reposición donde van unidades. Un `Units(u32)` lo cerraría, a costa de más `.0` en todo el código. Es una decisión de diseño discutible; ver las preguntas.

## Preguntas para discutir el diseño
1. ¿Qué errores de la hoja de cálculo del contexto son imposibles con esta biblioteca, y cuáles todavía se pueden cometer?
2. `Cents` tiene su campo `pub`. ¿Qué cambiaría si fuera privado, con un `Cents::new` y un método para leerlo? ¿Vale la pena aquí?
3. ¿Agregarías un `Units(u32)`? ¿Qué ganarías y qué costaría?
4. ¿Por qué `apply` recibe `&Movement` y no `Movement`? ¿Quién pierde algo si cambia?
5. Un compañero propone hacer `pub` los campos de `Stock` «para que las pruebas sean más fáciles». ¿Qué le respondes?
