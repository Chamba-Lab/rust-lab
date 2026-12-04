# 🧩 3.3 · Enums

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Representar un valor que es una de varias formas con un `enum`.
- Darle a cada forma (variante) solo los datos que tienen sentido en ella.
- Distinguir las variantes y sacar sus datos con `match`.
- Escribir una transición de estados que el compilador revisa.

## 💡 Por qué importa
En Python o JavaScript, el estado de un pedido suele ser un texto, `"on_the_way"`, más varios campos sueltos: `courier`, `minutes_left`, `reason`. Nada impide un pedido `"delivered"` con un `reason` de cancelación, ni un error de tipeo como `"on_teh_way"`. Con un `enum`, el estado es una lista cerrada de formas, cada forma lleva solo sus datos y el compilador revisa que trates todas.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/03-enums/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Un valor, varias formas posibles
Un **enum** (enumeración) define un tipo cuyos valores son exactamente una de varias **variantes**. Cada variante puede no llevar datos, llevar campos con nombre como un *struct* o llevar valores por posición como un *struct* de tupla:

```rust
pub enum Payment {
    Cash,
    Card { last_digits: u32 },
    Transfer(String),
}

let paid = Payment::Card { last_digits: 4821 };
```

Un `Payment` es efectivo, **o** tarjeta con sus dígitos, **o** transferencia con su banco: nunca dos a la vez, y una tarjeta no puede quedarse sin dígitos. Si conoces TypeScript, se parece a una unión con un campo `kind`, pero aquí el compilador es quien lo vigila.

### `match`: qué variante es
Para saber qué variante es un valor está `match`, que compara un valor con una lista de **patrones** y corre la rama del primero que coincide. Un patrón con nombres **extrae** los datos de la variante:

```rust
pub fn describe(payment: &Payment) -> String {
    match payment {
        Payment::Cash => String::from("efectivo"),
        Payment::Card { last_digits } => format!("tarjeta terminada en {last_digits}"),
        Payment::Transfer(bank) => format!("transferencia desde {bank}"),
    }
}
```

Cada rama es `patrón => expresión`, y `match` es una expresión: su valor es el de la rama que corrió, como un `if` (1.4). Si solo te importa la variante y no sus datos, `{ .. }` ignora los campos, y `(..)` los valores de una variante de tupla:

```rust
Payment::Card { .. } => true,
Payment::Transfer(..) => true,
```

Un `match` tiene que cubrir **todas** las variantes; el lab 3.4 lo explica a fondo, con más formas de patrones.

### Métodos en un `enum`
Un `enum` también puede tener un bloque `impl`, como un *struct* (3.2). Dentro de un método, `match self` distingue la variante.

## 📚 Documentación
- [The Rust Book, 6.1: Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)
- [The Rust Book, 6.2: The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
- [Rust by Example: Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es parte de una app de delivery. Define dos `enum`, ya escritos:

| Tipo | Variantes |
|---|---|
| `Size` | El tamaño de una bebida: `Small`, `Medium` o `Large`, sin datos |
| `OrderStatus` | El estado de un pedido: `Received`; `Preparing`, con los minutos que faltan; `OnTheWay`, con el repartidor; `Delivered`; o `Cancelled`, con el motivo |

Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `Size::price` | El precio de una bebida de ese tamaño, en céntimos | 1 |
| `is_finished` | Si el pedido ya terminó | 2 |
| `customer_message` | El mensaje que ve el cliente | 3 |
| `advance` | El estado siguiente de un pedido | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · El precio de cada tamaño
Una bebida chica cuesta 500 céntimos, una mediana 700 y una grande 900.

- [ ] Escribe el cuerpo de `price` con `match self`, una rama por variante.
- [ ] Corre `cargo test task1`.

**Validado por:** `task1_price_of_each_size`

### Tarea 2 · ¿Terminó el pedido?
Un pedido terminó si fue entregado o cancelado.

🔮 **Predict first:** ¿puede una función leer el repartidor de un pedido con `status.courier`, sin `match`? Elige: sí, si el pedido está en camino · sí, siempre · no compila.

- [ ] Agrega temporalmente esta función al final de `lib.rs` y corre `cargo test task2`:

  ```rust
  pub fn courier_name(status: &OrderStatus) -> String {
      status.courier.clone()
  }
  ```

- [ ] Compara lo que muestra con tu predicción, y borra la función.
- [ ] Escribe el cuerpo de `is_finished` con una rama por variante. En las que tienen datos, escribe primero los nombres de sus campos, como `OrderStatus::Preparing { minutes_left } => false`.
- [ ] Corre `cargo test task2`: pasa. Ahora borra la línea `#![allow(unused_variables)]` y corre `cargo build`. Entre los avisos de las funciones que siguen en `todo!()`, lee los de `is_finished` y cambia esos patrones por `{ .. }`. Después vuelve a poner la línea, hasta terminar.

**Validado por:** `task2_finished_orders`

### Tarea 3 · El mensaje para el cliente
| Estado | Mensaje |
|---|---|
| `Received` | `Recibimos tu pedido` |
| `Preparing { minutes_left: 12 }` | `Tu pedido estará listo en 12 minutos` |
| `OnTheWay { courier: "Ana" }` | `Ana está llevando tu pedido` |
| `Delivered` | `Tu pedido fue entregado` |
| `Cancelled { reason: "sin stock" }` | `Tu pedido fue cancelado: sin stock` |

- [ ] Escribe el cuerpo, extrayendo los datos de cada variante en su patrón.
- [ ] Corre `cargo test task3`.

**Validado por:** `task3_message_for_the_customer`

### Tarea 4 · Avanzar un pedido
`advance` recibe el estado **por valor** y devuelve el siguiente:

| Estado actual | Estado siguiente |
|---|---|
| `Received` | `Preparing` con 15 minutos |
| `Preparing` | `OnTheWay` con el repartidor que recibe `advance` |
| `OnTheWay` | `Delivered` |
| `Delivered` o `Cancelled` | El mismo, sin cambios |

- [ ] Escribe el cuerpo. Un pedido cancelado conserva su motivo: extráelo y úsalo para armar el resultado.
- [ ] Borra la rama de `Cancelled` y corre `cargo test task4`. Lee el error y devuelve la rama.
- [ ] Corre `cargo test task4`.

**Validado por:** `task4_advance_an_order`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `enum T { A, B { x: u32 }, C(String) }` | Define un tipo con tres variantes: sin datos, con campos y con valores por posición |
| `T::B { x: 5 }` | Crea un valor de la variante `B` |
| `match v { patrón => expresión, … }` | Corre la rama del primer patrón que coincide con `v` |
| `T::B { x } =>` | Coincide con `B` y deja su campo en la variable `x` |
| `T::B { .. }`, `T::C(..)` | Coincide con la variante sin mirar sus datos |
| `match self` | Dentro de un método, distingue la variante de la instancia |

## 💼 En proyectos reales
- Modelar estados con un `enum` con datos es uno de los patrones más usados en Rust: estados de un pedido, de una conexión, de un pago. Un estado imposible, como «entregado y con motivo de cancelación», ni siquiera se puede escribir.
- Muchos equipos evitan `_ =>` (3.4) en los `match` sobre sus propios `enum`, justamente para que agregar una variante nueva haga fallar la compilación en cada lugar que debe tratarla.
- La biblioteca estándar está llena de `enum`: el 3.5 presenta `Option`, que reemplaza a `null`, y el bloque 4 `Result`, que reemplaza a las excepciones.

## 🆘 Pistas
<details><summary>Tarea 3</summary>

1. En `OrderStatus::Preparing { minutes_left } =>`, `minutes_left` ya es una variable que puedes usar en `format!`.
2. Para las variantes sin datos, `String::from("…")`.
</details>

<details><summary>Tarea 4</summary>

1. `OrderStatus::Received => OrderStatus::Preparing { minutes_left: 15 },`.
2. `OrderStatus::Cancelled { reason } => OrderStatus::Cancelled { reason },`: el motivo se mueve del estado viejo al nuevo, sin copiarse.
</details>

## 🎤 Autoevaluación
1. ¿Qué evita un `enum` que no evita un texto como `"on_the_way"`?
2. ¿Por qué no puedes leer `status.courier` directamente?
3. ¿Qué hace `{ .. }` en un patrón, y cuándo lo usas?
4. ¿Por qué `advance` recibe el estado por valor y no `&OrderStatus`?
5. Agregas una variante `Returned` a `OrderStatus`. ¿Qué te dice el compilador, y dónde?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11 con Git Bash y Rust 1.100.1.

**Tarea 1.**

```rust
match self {
    Size::Small => 500,
    Size::Medium => 700,
    Size::Large => 900,
}
```

**Tarea 2.** `courier_name` no compila:

```text
error[E0609]: no field `courier` on type `&OrderStatus`
   |
   |     status.courier.clone()
   |            ^^^^^^^ unknown field
```

Un `OrderStatus` no tiene campos: los tiene cada variante, y solo `OnTheWay` tiene repartidor. Hay que preguntar primero qué variante es.

Con los nombres de los campos en los patrones, compila con un aviso por cada campo que no usas:

```text
warning: unused variable: `minutes_left`
   |
   |         OrderStatus::Preparing { minutes_left } => false,
   |                                  ^^^^^^^^^^^^ help: try ignoring the field: `minutes_left: _`
```

`{ .. }` ignora todos los campos de una vez:

```rust
match status {
    OrderStatus::Received => false,
    OrderStatus::Preparing { .. } => false,
    OrderStatus::OnTheWay { .. } => false,
    OrderStatus::Delivered => true,
    OrderStatus::Cancelled { .. } => true,
}
```

El 3.4 muestra cómo juntar las ramas que dan lo mismo.

**Tarea 3.**

```rust
match status {
    OrderStatus::Received => String::from("Recibimos tu pedido"),
    OrderStatus::Preparing { minutes_left } => {
        format!("Tu pedido estará listo en {minutes_left} minutos")
    }
    OrderStatus::OnTheWay { courier } => format!("{courier} está llevando tu pedido"),
    OrderStatus::Delivered => String::from("Tu pedido fue entregado"),
    OrderStatus::Cancelled { reason } => format!("Tu pedido fue cancelado: {reason}"),
}
```

**Tarea 4.** Sin la rama de `Cancelled`, no compila:

```text
error[E0004]: non-exhaustive patterns: `OrderStatus::Cancelled { .. }` not covered
   |
   |     match status {
   |           ^^^^^^ pattern `OrderStatus::Cancelled { .. }` not covered
```

```rust
match status {
    OrderStatus::Received => OrderStatus::Preparing { minutes_left: 15 },
    OrderStatus::Preparing { .. } => OrderStatus::OnTheWay {
        courier: courier.to_string(),
    },
    OrderStatus::OnTheWay { .. } => OrderStatus::Delivered,
    OrderStatus::Delivered => OrderStatus::Delivered,
    OrderStatus::Cancelled { reason } => OrderStatus::Cancelled { reason },
}
```

Si un pedido en camino pasara a `OnTheWay` con el repartidor nuevo en vez de a `Delivered`, la prueba falla con `left: OnTheWay { courier: "Luis" }`.

**Autoevaluación.**
1. Los valores que no existen: un error de tipeo no compila, y cada estado lleva solo sus datos, así que no hay un «entregado con motivo de cancelación».
2. Porque el campo es de una variante, no del tipo. El compilador no sabe si el pedido está en camino hasta que lo preguntas con `match`.
3. Coincide con la variante sin mirar sus campos. Se usa cuando la rama no necesita los datos.
4. Porque el resultado puede reusar datos del estado viejo, como el motivo de una cancelación, sin copiarlos: se mueven. Con `&OrderStatus` habría que clonarlos.
5. `E0004` en cada `match` sobre `OrderStatus` que no la trata: `is_finished`, `customer_message` y `advance`. El compilador te da la lista de lugares que debes actualizar.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
