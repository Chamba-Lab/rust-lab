# 🧩 3.6 · Módulos y visibilidad

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Repartir una biblioteca en módulos, cada uno en su archivo, con `mod`.
- Nombrar lo que está en otro módulo con rutas (`crate::`, `super::`) y traerlo con `use`.
- Decidir qué se ve desde fuera con `pub`, `pub(crate)` y nada, en funciones, módulos y campos.
- Ofrecer una ruta corta a quien usa tu biblioteca con `pub use`.

## 💡 Por qué importa
Hasta ahora todo vivió en un `lib.rs`. Un proyecto real tiene miles de líneas, y un solo archivo se vuelve imposible de leer. Pero repartir el código no es solo ordenarlo: es decidir qué es la **interfaz** de tu biblioteca, lo que otros pueden usar y en lo que confían, y qué es un detalle interno que puedes cambiar mañana sin romper a nadie. En Python, un `_` delante del nombre es una sugerencia; en Rust, lo privado no compila desde fuera.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/06-modules-and-visibility/starter
```

Tu trabajo va en los archivos de [`starter/src/`](starter/src/). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Módulos y rutas
Un **módulo** (*module*) es un espacio con nombre para funciones, tipos y otros módulos. Todo paquete tiene un módulo raíz, el **crate**: para una biblioteca, `lib.rs`. Dentro de él, `mod` declara módulos, que pueden ir anidados:

```rust
pub mod school {
    pub mod grades {
        pub fn passed(grade: u32) -> bool {
            grade >= super::PASSING
        }
    }

    const PASSING: u32 = 11;

    pub fn report(grade: u32) -> &'static str {
        if grades::passed(grade) { "aprueba" } else { "desaprueba" }
    }
}
```

Para nombrar algo de otro módulo se usa una **ruta** con `::`, como en un sistema de carpetas: `crate::school::report` empieza desde la raíz, `super::PASSING` sube un nivel, y `grades::passed` baja desde el módulo actual. `use` trae un nombre para no repetir la ruta: después de `use crate::school::grades::passed;`, basta con `passed(15)`.

### Un módulo por archivo
Un módulo grande va en su propio archivo. En `lib.rs`, `mod money;`, con punto y coma y sin cuerpo, le dice al compilador: «el contenido está en `src/money.rs`». Cada archivo es un módulo; no se escribe `mod money { … }` dentro de él. Es lo mismo que el `mod` con llaves, solo que en otro archivo.

### Quién ve qué
Todo es **privado** por defecto: lo ve su módulo y los módulos que están dentro de él. Por eso `grades` puede leer `super::PASSING`, que no es `pub`. Para abrirlo hay niveles:

| Marca | Lo ve |
|---|---|
| (nada) | Su módulo y sus módulos hijos |
| `pub(crate)` | Todo el *crate*, pero nadie de fuera |
| `pub` | Cualquiera que pueda llegar al módulo que lo contiene |

Dos detalles importan. Un `pub` dentro de un módulo privado sigue siendo inalcanzable desde fuera, porque el camino está cerrado. Y en un *struct* cada campo tiene su propia visibilidad: un `pub struct` puede tener campos privados, que solo los métodos de su módulo pueden leer y cambiar (3.2).

Las pruebas de `tests/` son otro *crate*: usan tu biblioteca desde fuera, como lo haría cualquiera, y solo ven lo `pub`.

### `pub use`: una ruta corta para quien usa tu biblioteca
`pub use inventory::Product;` en `lib.rs` hace que `Product` también se pueda nombrar como `store::Product`. Quien usa la biblioteca no necesita conocer cómo la ordenaste por dentro, y tú puedes mover `Product` de módulo sin romperle nada.

## 📚 Documentación
- [The Rust Book, 7: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Rust Book, 7.5: Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
- [The Rust Reference: Visibility and Privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)

## 🧭 Escenario

### El código
[`starter/src/`](starter/src/) es la biblioteca `store` de una tienda de abarrotes. El dinero va en céntimos.

| Archivo | Módulo | Qué tiene |
|---|---|---|
| [`lib.rs`](starter/src/lib.rs) | La raíz | Declara los tres módulos y ofrece `store::Product` con `pub use` |
| [`money.rs`](starter/src/money.rs) | `money`, público | `format_soles`, que muestra un monto |
| [`inventory.rs`](starter/src/inventory.rs) | `inventory`, público | `Product`, con nombre público y precio y existencias privados, y `receipt_line` |
| [`rules.rs`](starter/src/rules.rs) | `rules`, **privado** | `MAX_PER_SALE`: no se venden más de 10 unidades de un producto en una venta |

Hay cuerpos como `todo!()` en `money.rs` y en `inventory.rs`:

| Función | Archivo | Tarea |
|---|---|---|
| `format_soles` | `money.rs` | 1 |
| `Product::new`, `price`, `stock` | `inventory.rs` | 2 |
| `Product::sell` | `inventory.rs` | 3 |
| `receipt_line` | `inventory.rs` | 4 |

La línea `#![allow(unused_variables, dead_code)]` de `lib.rs` apaga, en todos los módulos, los avisos de lo que todavía no se usa; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · Mostrar un monto
`format_soles` muestra un monto en céntimos como soles con dos decimales: 1250 es `S/ 12.50`, y 5 es `S/ 0.05`.

- [ ] Abre `money.rs` y escribe el cuerpo con `format!`. Los soles son la división entera entre 100, y los céntimos, el resto (`%`, 1.5).
- [ ] Corre `cargo test task1`. Si 5 sale como `S/ 0.5`, el resto necesita dos cifras: `{:02}` en `format!` rellena con ceros a la izquierda hasta 2 cifras.

**Validado por:** `task1_format_an_amount`

### Tarea 2 · Un producto
- [ ] En `inventory.rs`, escribe `Product::new` y los métodos `price` y `stock`, que solo devuelven su campo.
- [ ] Corre `cargo test task2`.

- [ ] Comprueba lo que dicen los Conceptos sobre los campos privados: crea `tests/mine.rs` con esta prueba y corre `cargo test --test mine`.

  ```rust
  use store::Product;

  #[test]
  fn change_the_price() {
      let mut rice = Product::new("Arroz", 420, 25);
      rice.price = 0;
  }
  ```

- [ ] Lee el error y borra `tests/mine.rs`: mientras exista y no compile, `cargo test` no corre ninguna prueba.

**Validado por:** `task2_create_a_product`

### Tarea 3 · Vender
`sell` vende `quantity` unidades y devuelve lo que cuestan. Devuelve `None`, sin cambiar nada, si no hay existencias suficientes o si la cantidad pasa de `MAX_PER_SALE`.

- [ ] Escribe el cuerpo usando `MAX_PER_SALE` tal cual, sin ruta, y corre `cargo test task3`. Lee el error y su `help`, y agrega la línea `use` que sugiere al principio de `inventory.rs`.
- [ ] Termina el cuerpo con lo del 3.5: `checked_sub` para las existencias.
- [ ] Corre `cargo test task3`.

🔮 **Predict first:** `rules` es un módulo privado y `MAX_PER_SALE` es `pub(crate)`: las dos cosas cierran el paso a una prueba de `tests/`. Si una prueba lee `store::rules::MAX_PER_SALE`, ¿cuál de las dos reporta el compilador? Elige: que el módulo es privado · que la constante es `pub(crate)` · las dos.

- [ ] Crea de nuevo `tests/mine.rs`, con `#[test] fn peek() { assert_eq!(store::rules::MAX_PER_SALE, 10); }`, corre `cargo test --test mine` y compara. Después borra `tests/mine.rs`.

**Validado por:** `task3_sell_a_product`

### Tarea 4 · Una línea de la boleta
`receipt_line` arma una línea de la boleta: `3 × Arroz: S/ 12.60`. El monto se muestra con la función de la tarea 1, que vive en otro módulo.

- [ ] Agrega en `inventory.rs` un `use` para `format_soles`, con una ruta que empiece en `crate::`.
- [ ] Escribe el cuerpo. El símbolo `×` es un carácter más dentro del texto.
- [ ] Corre `cargo test task4`.

**Validado por:** `task4_line_of_a_receipt`

Al final, borra la línea `#![allow(unused_variables, dead_code)]` de `lib.rs` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `mod nombre;` | Declara un módulo cuyo contenido está en `src/nombre.rs` |
| `mod nombre { … }` | Declara un módulo en el mismo archivo |
| `crate::a::b` | Una ruta desde la raíz del *crate* |
| `super::x` | `x` en el módulo padre |
| `use crate::a::b;` | Trae `b` para nombrarlo sin la ruta |
| `pub`, `pub(crate)` | Visible para todos, o solo dentro del *crate* |
| `pub use a::B;` | Ofrece `B` también desde el módulo actual |
| `format!("{:02}", n)` | `n` con al menos 2 cifras, con ceros a la izquierda |

## 💼 En proyectos reales
- Lo `pub` de una biblioteca es una promesa: cambiarlo rompe a quien la usa. Por eso se empieza privado y se abre solo lo necesario. `pub(crate)` es el punto medio para lo que comparten tus módulos pero nadie más debería tocar.
- `pub use` en `lib.rs` es la forma normal de diseñar la entrada de una biblioteca: la documentación muestra `store::Product`, y el orden interno de las carpetas queda libre.
- También existe la forma vieja, `src/inventory/mod.rs` en vez de `src/inventory.rs`. Funciona igual y la verás en proyectos antiguos. Un `src/money.rs` sin submódulos siempre funcionó; lo que agregó Rust 1.30, en 2018, es que `inventory.rs` pueda tener submódulos en una carpeta `inventory/` sin un `mod.rs`, y desde entonces se prefiere así para no llenar el editor de archivos llamados `mod.rs`.
- Las pruebas que viven en `tests/` prueban solo la interfaz pública, como un usuario real. Para probar una función privada, Rust permite pruebas dentro del mismo archivo (`#[cfg(test)] mod tests`), que el lab 6.2 presenta.

## 🆘 Pistas
<details><summary>Tarea 1</summary>

1. `format!("S/ {}.{:02}", …, …)`.
2. Los soles son `cents / 100`, y los céntimos, `cents % 100`.
</details>

<details><summary>Tarea 3</summary>

1. Primero revisa el límite: si `quantity > MAX_PER_SALE`, devuelve `None`.
2. `let stock_left = self.stock.checked_sub(quantity)?;` y después actualiza `self.stock` y devuelve `Some(self.price * quantity)`.
</details>

## 🎤 Autoevaluación
1. ¿Qué le dice `mod money;` al compilador?
2. ¿Qué diferencia hay entre `pub` y `pub(crate)`? Da un ejemplo de cada uno en esta biblioteca.
3. ¿Por qué `Product` es `pub` pero `price` no? ¿Qué se gana?
4. ¿Por qué las pruebas de `tests/` no pueden leer `MAX_PER_SALE`, pero `inventory.rs` sí?
5. Mañana mueves `Product` a un módulo nuevo, `catalog`. ¿Qué tienes que cambiar para que el código de quien usa `store::Product` siga compilando?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11 con Git Bash y Rust 1.100.1.

**Tarea 1.** Con `{}` en vez de `{:02}`, 5 céntimos dan `left: "S/ 0.5", right: "S/ 0.05"`.

```rust
format!("S/ {}.{:02}", cents / 100, cents % 100)
```

**Tarea 2.**

```rust
pub fn new(name: &str, price: u32, stock: u32) -> Self {
    Self {
        name: name.to_string(),
        price,
        stock,
    }
}
```

`price` devuelve `self.price`, y `stock`, `self.stock`. Cambiar el precio desde una prueba no compila:

```text
error[E0616]: field `price` of struct `store::Product` is private
   |
   |     rice.price = 0;
   |          ^^^^^ private field
```

Desde fuera de `inventory`, un `Product` solo se cambia a través de sus métodos. Nadie puede dejarlo con existencias negativas ni con un precio inventado.

**Tarea 3.** Sin el `use`, no compila, y el compilador sabe qué falta:

```text
error[E0425]: cannot find value `MAX_PER_SALE` in this scope
…
help: consider importing this constant
   |
 3 + use crate::rules::MAX_PER_SALE;
```

```rust
pub fn sell(&mut self, quantity: u32) -> Option<u32> {
    if quantity > MAX_PER_SALE {
        return None;
    }
    let stock_left = self.stock.checked_sub(quantity)?;
    let total = self.price.checked_mul(quantity)?;
    self.stock = stock_left;
    Some(total)
}
```

Las existencias se actualizan al final, cuando ya no puede salir nada mal: así un `None` no deja nada a medias.

Desde `tests/`, la constante no se alcanza:

```text
error[E0603]: module `rules` is private
   |
   |     assert_eq!(store::rules::MAX_PER_SALE, 10);
   |                       ^^^^^  ------------ constant `MAX_PER_SALE` is not publicly re-exported
```

El camino se corta en `rules`, que es privado. Aunque el módulo fuera `pub`, `pub(crate)` seguiría cerrando la constante para otros *crates*. Y si en `rules.rs` la constante no tuviera ninguna marca, ni siquiera `inventory` podría usarla: `` error[E0603]: constant `MAX_PER_SALE` is private ``, porque sería privada de `rules` y `inventory` no es su hijo.

**Tarea 4.**

```rust
use crate::money::format_soles;

pub fn receipt_line(product: &Product, quantity: u32) -> String {
    let total = format_soles(product.price * quantity);
    format!("{quantity} × {}: {total}", product.name)
}
```

`receipt_line` puede leer `product.price` porque está en el mismo módulo que `Product`.

**Autoevaluación.**
1. Que existe un módulo `money` hijo del actual, y que su contenido está en `src/money.rs`.
2. `pub` lo ve cualquiera, también otros *crates*: `format_soles`. `pub(crate)` solo el código de esta biblioteca: `MAX_PER_SALE`.
3. Así nadie fuera de `inventory` puede poner un precio o unas existencias que rompan las reglas, y puedes cambiar cómo se guardan sin romper a quien usa `Product`.
4. Porque `tests/` es otro *crate*, y el módulo `rules` es privado y la constante es `pub(crate)`. `inventory` está en el mismo *crate*, así que `pub(crate)` le alcanza.
5. Solo el `pub use` de `lib.rs`: `pub use catalog::Product;`. Quien escribe `store::Product` no nota el cambio.
</details>

La solución completa está en [`solution/src/`](solution/src/).
