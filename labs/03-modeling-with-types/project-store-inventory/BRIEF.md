# 📋 Brief · Proyecto: inventario de una tienda

## La pregunta del dominio
> ¿Puede el inventario quedar en un estado imposible (existencias negativas, unidades sumadas a soles, una venta a medias) por más que alguien use mal la biblioteca?

## Contexto
Una tienda de abarrotes lleva sus existencias en una hoja de cálculo. Cada tanto aparecen cosas raras: un producto con -3 unidades, una venta que bajó las unidades pero no sumó el dinero, una celda de «unidades» con un precio pegado. Te piden una biblioteca en Rust que lleve las existencias de un producto y el dinero que movió, construida de tal manera que esos errores **no se puedan escribir**: no que se detecten después, sino que el compilador o la propia biblioteca los impidan.

## Dominio
| Concepto | Reglas |
|---|---|
| Dinero | Siempre en céntimos. En la interfaz pública, con el tipo `Cents`, nunca un `u32` suelto: un número de unidades no puede pasar por dinero, ni al revés. Por dentro, los campos privados guardan lo que prefieras |
| Movimiento | Una compra al proveedor (unidades y costo por unidad), una venta (unidades y precio por unidad) o una pérdida (unidades rotas, vencidas o robadas). Cada uno lleva solo sus datos |
| Movimiento imposible | Cero unidades; sacar más unidades de las que hay; o números que no caben en un `u32`. Se rechaza y **no cambia nada** |
| Nivel de reposición | Con existencias en ese nivel o por debajo, hay que comprar más |
| Ganancia | Lo vendido menos lo comprado, en céntimos. Puede ser negativa |

## Contrato
Una biblioteca de Cargo cuyo paquete se llama **`stock`**, con estos tipos y funciones públicos en la raíz (`stock::Cents`, `stock::Stock`…), vivan en el módulo que vivan:

```rust
pub struct Cents(pub u32);

pub enum Movement {
    Purchase { units: u32, unit_cost: Cents },
    Sale { units: u32, unit_price: Cents },
    Loss { units: u32 },
}

pub enum StockStatus {
    OutOfStock,
    Low { units: u32 },
    Available { units: u32 },
}
```

`Cents`, `Movement` y `StockStatus` llevan `#[derive(Debug, PartialEq)]`. `Stock` es un *struct* **sin campos públicos**, con estos métodos:

| Método | Devuelve |
|---|---|
| `Stock::new(name: &str, reorder_level: u32) -> Stock` | Un producto sin unidades, sin dinero movido y sin ventas |
| `name(&self) -> &str` | El nombre |
| `units(&self) -> u32` | Las unidades en existencia |
| `spent(&self) -> Cents` | Lo pagado en todas las compras |
| `revenue(&self) -> Cents` | Lo cobrado en todas las ventas |
| `profit(&self) -> i64` | `revenue` menos `spent`, en céntimos |
| `last_sale_price(&self) -> Option<Cents>` | El precio por unidad de la última venta, si hubo alguna |
| `status(&self) -> StockStatus` | `OutOfStock` con 0 unidades; `Low` hasta el nivel de reposición, incluido; si no, `Available` |
| `apply(&mut self, movement: &Movement) -> bool` | Aplica el movimiento y devuelve `true`, o lo rechaza, sin cambiar nada, y devuelve `false` |

Y una función:

| Función | Devuelve |
|---|---|
| `apply_all(stock: &mut Stock, movements: &[Movement]) -> usize` | Aplica los movimientos en orden y devuelve cuántos rechazó. Un rechazo no detiene a los siguientes |

Ejemplo:

```rust
let mut rice = Stock::new("Arroz", 5);
rice.apply(&Movement::Purchase { units: 20, unit_cost: Cents(300) });  // true
rice.apply(&Movement::Sale { units: 3, unit_price: Cents(450) });      // true
rice.apply(&Movement::Sale { units: 50, unit_price: Cents(450) });     // false: hay 17
rice.units()            // 17
rice.profit()           // 1350 - 6000 = -4650
rice.last_sale_price()  // Some(Cents(450))
```

**Errores:** no hay `Result` todavía (bloque 4). Un movimiento imposible se informa con `false` y no deja rastros.

## Criterios de aceptación
1. **Dado** un producto nuevo, **cuando** lo consultas, **entonces** no tiene unidades, ni dinero, ni última venta, y está agotado. → `a_new_product_has_nothing`
2. **Dado** un producto, **cuando** aplicas compras, ventas y pérdidas posibles, **entonces** las unidades y el dinero cambian según cada tipo, y la ganancia puede ser negativa. → `a_purchase_*`, `a_sale_*`, `a_loss_*`, `profit_can_be_negative`
3. **Dado** un movimiento imposible, **cuando** lo aplicas, **entonces** devuelve `false` y el producto queda **exactamente** igual: unidades, dinero y última venta. → `selling_more_*`, `zero_units_*`, `numbers_too_large_*`
4. **Dado** un nivel de reposición, **cuando** consultas el estado, **entonces** el nivel mismo ya cuenta como bajo. → `status_follows_the_reorder_level`
5. **Dada** una lista de movimientos, **cuando** la aplicas, **entonces** se aplican en orden los posibles y se cuentan los rechazados. → `a_day_of_movements_counts_the_rejected_ones`

Las pruebas están en [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs). El README dice cómo correrlas contra tu implementación.

## Requisitos no funcionales
| Requisito | Lo enseñó |
|---|---|
| `Stock` no tiene campos públicos: solo `apply` cambia las existencias | Labs 3.2 y 3.6 |
| El dinero es `Cents` en toda la interfaz pública, nunca un `u32` suelto | Lab 3.1 (💼, *newtype*) |
| Cada variante de `Movement` lleva solo sus datos, y cada `match` sobre ella trata todas las variantes, sin `_` | Labs 3.3 y 3.4 |
| Ninguna cuenta puede detener el programa: sumas, restas y productos con `checked_*` | Lab 3.5 |
| Un rechazo no deja nada a medias: se calcula todo antes de cambiar el primer campo | Lab 3.6 (`sell`) |
| La biblioteca está repartida en al menos dos módulos, y la raíz ofrece los nombres del contrato con `pub use` | Lab 3.6 |
| `cargo test` sin avisos | Lab 1.2 |

## Lo nuevo de este proyecto
- **`i64` para la ganancia:** lo vendido menos lo comprado puede ser negativo, y un `u32` no lo admite. `i64` es un entero con signo de 64 bits (1.2), y `x as i64` convierte un `u32` sin perder nada, porque todo `u32` cabe.
- **Un `Option` como campo:** `last_sale_price` arranca en `None` y pasa a `Some` con la primera venta. Un campo puede ser de cualquier tipo, también un `Option`; y `last_sale_price()` devuelve un `Option<Cents>`.
- **Crear la biblioteca:** como en el 1.P, `cargo new --lib my-stock --name stock`, con los tipos y las firmas con `todo!()` para que las pruebas compilen desde el principio.

## Fijo y libre
- **Fijo:** el nombre del paquete (`stock`), los tipos y las firmas del contrato, las reglas del dominio, Rust 1.100.1 y solo la biblioteca estándar.
- **A tu elección:** los campos privados de `Stock`, qué módulos creas y cómo los llamas, qué funciones privadas agregas y si escribes tus propias pruebas.

## Fuera de alcance
- **Varios productos:** un inventario completo guarda muchos `Stock` y los busca por nombre o código. Eso necesita colecciones que crecen: `Vec` (4.3) y `HashMap` (4.4).
- **Decir por qué se rechazó:** `false` no dice si faltaron unidades o si fue cero. Un error con su motivo es un `Result` con un tipo de error propio, del bloque 4.
- **Devoluciones de clientes:** devolver unidades y dinero de una venta anterior obliga a recordar las ventas. Queda como extensión, después de `Vec`.
- **Costo promedio de las existencias:** contabilidad de verdad (PEPS, promedio ponderado); otro proyecto.
