# 🧩 2.2 · Ownership

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Explicar las tres reglas de *ownership* (propiedad) y aplicarlas a un `String`.
- Predecir cuándo una asignación o una llamada **mueve** un valor y cuándo lo **copia**.
- Decidir entre clonar un valor y reordenar el código para no necesitar el clon.
- Recibir un valor en una función, cambiarlo y devolverle la propiedad a quien llamó.

## 💡 Por qué importa
En el 2.1 viste que Rust libera la memoria del heap al terminar el alcance del dueño de cada valor. Para que eso funcione, cada valor tiene que tener **un solo** dueño: si dos variables creyeran ser dueñas del mismo texto, las dos lo liberarían, y eso es el *double free* de C. En Python, `b = a` deja dos nombres apuntando al mismo objeto; en Rust esa línea hace otra cosa, y entenderla es entender el error de compilación más frecuente del lenguaje.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/02-ownership-and-borrowing/02-ownership/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Un texto en el heap: `String`
En este lab el valor de ejemplo es un `String`, un texto que puede crecer: su parte fija vive en el stack y sus letras en el heap, como viste en el 2.1. El lab 2.5 lo estudia a fondo; aquí basta con esto:

| Código | Qué hace |
|---|---|
| `String::from("café")` | Crea un `String` con ese texto |
| `String::new()` | Crea un `String` vacío |
| `texto.len()` | Cuántos bytes ocupa, como `usize`. En un texto sin tildes, es el número de letras |
| `texto.is_empty()` | Si está vacío |
| `texto.push_str(" fin")` | Agrega texto al final del mismo `String` |
| `format!("{a}, {b}")` | Arma un `String` **nuevo** con plantilla, como `println!` |

Un `String` se compara con `==`, también contra un texto entre comillas: `String::from("té") == "té"` es `true`.

### Las tres reglas (*ownership rules*)
1. Cada valor tiene una variable que es su **dueña** (*owner*).
2. Hay un solo dueño a la vez.
3. Cuando el dueño termina su alcance, el valor se suelta (*drop*).

La tercera ya la viste en el 2.1. Las otras dos explican lo que sigue.

### Mover un valor (*move*)
¿Qué hace `let b = a;` cuando `a` es un `String`? Copiar las letras del heap sería caro, y copiar solo la parte del stack dejaría dos dueños del mismo texto, contra la regla 2. Rust hace lo segundo y además **pasa la propiedad**: después de esa línea, `b` es la dueña y `a` ya no es dueña de nada. A eso se le llama **mover** (*move*).

```rust
let a = String::from("café");
let b = a;              // el String se mueve de a hacia b
println!("{b}");        // b es la dueña: café
```

Pasar un valor a una función también lo mueve: el parámetro pasa a ser el dueño. Y devolverlo lo mueve de vuelta hacia quien llamó.

```rust
fn shout(text: String) -> String {
    format!("{text}!")
}

let order = String::from("café");
let loud = shout(order);   // order se mueve al parámetro text; loud recibe el resultado
```

### Copiar en vez de mover: `Copy`
Con los números del bloque 1 nunca pasó nada de esto: `let y = x;` dejaba usables a las dos. Los tipos que viven enteros en el stack y son baratos de duplicar (enteros, `f64`, `bool`, `char`, y las tuplas y arreglos hechos solo de ellos) implementan **`Copy`**: asignarlos hace una copia completa y el original sigue siendo dueño de su propia copia. `String` no es `Copy`, porque copiar su parte del stack no copia sus letras.

```rust
let price: u32 = 5;
let (a, b) = (price, price);   // dos copias; price sigue usable
```

### Duplicar a propósito: `.clone()`
Cuando de verdad necesitas dos `String` independientes, lo pides con **`.clone()`**: crea un `String` nuevo, con sus propias letras copiadas en el heap. El nombre es explícito a propósito: clonar cuesta memoria y tiempo, y Rust quiere que se vea en el código.

```rust
let original = String::from("té");
let copy = original.clone();   // dos dueños, de dos textos distintos
```

## 📚 Documentación
- [The Rust Book, 4.1: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [El trait `Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html) y [el trait `Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html)
- [Índice de errores: E0382](https://doc.rust-lang.org/error_codes/E0382.html) y [E0596](https://doc.rust-lang.org/error_codes/E0596.html)
- [El tipo `String`](https://doc.rust-lang.org/std/string/struct.String.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) maneja los pedidos de una cafetería. Un pedido es un `String`, como `"café, empanada"`, y cada función lo recibe por valor: es su dueña. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `add_item` | El pedido con un producto más al final | 1 |
| `two_tickets` | Dos tickets iguales del pedido: cocina y cliente | 2 |
| `order_with_length` | El pedido y cuántos bytes tiene | 3 |
| `mark_paid` | El pedido marcado como pagado | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`. En este lab casi todos los errores aparecen al compilar, antes de que corra una prueba: lee el mensaje entero, con sus flechas.

## ✅ Tareas

### Tarea 1 · Agregar un producto
`add_item` recibe el pedido y un producto nuevo, los dos como `String`, y devuelve el pedido con el producto al final, separado por `", "`: `"café"` y `"empanada"` dan `"café, empanada"`. Un pedido vacío pasa a ser solo el producto.

- [ ] Si el pedido está vacío, devuelve el producto; si no, arma el resultado con `format!`.
- [ ] Corre `cargo test task1`. Mira en la prueba cómo usa el resultado de una llamada como pedido de la siguiente: la propiedad va y vuelve.

**Validado por:** `task1_add_an_item_to_the_order`

### Tarea 2 · Dos tickets
La cocina y el cliente necesitan cada uno su ticket, con el mismo texto. `two_tickets` devuelve una tupla con los dos.

🔮 **Predict first:** si el cuerpo de `two_tickets` es `(order, order)`, ¿qué pasa? Elige una opción: devuelve dos tickets iguales · el segundo ticket sale vacío · no compila.

- [ ] Escribe ese cuerpo y corre `cargo test task2`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que devuelva dos tickets independientes.

**Validado por:** `task2_two_identical_tickets`

### Tarea 3 · El pedido y su largo
`order_with_length` devuelve el pedido sin cambios y cuántos bytes tiene, en una tupla: `"pan"` da `("pan", 3)`.

🔮 **Predict first:** ¿compila el cuerpo `(order, order.len())`? Elige: sí · no.

- [ ] Escribe ese cuerpo y corre `cargo test task3`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que pase la prueba **sin** usar `.clone()`.

**Validado por:** `task3_order_and_its_length`

### Tarea 4 · Marcar como pagado
`mark_paid` agrega `" (pagado)"` al final del mismo pedido y lo devuelve: `"café"` da `"café (pagado)"`.

- [ ] Escribe el cuerpo con `order.push_str(" (pagado)");` seguido de `order`, y corre `cargo test task4`.
- [ ] El compilador no lo acepta. Lee su mensaje, incluido el `help`, y deja una versión que compile **sin** crear un `String` nuevo.

**Validado por:** `task4_mark_the_order_as_paid`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `let b = a;` | Mueve `a` hacia `b`, o la copia si su tipo es `Copy` |
| `valor.clone()` | Crea un valor nuevo e independiente, copiando también lo que tiene en el heap |
| `fn f(x: String)` | `f` recibe la propiedad de su argumento |
| `fn f(...) -> String` | `f` devuelve la propiedad del resultado a quien llama |

## 💼 En proyectos reales
- Un `.clone()` en cada línea que no compila es el atajo típico de las primeras semanas. Compila, pero copia datos en el heap sin necesidad, y en una revisión de código se pregunta por cada uno. La tarea 3 muestra que a veces basta con reordenar.
- Recibir un `String`, cambiarlo y devolverlo funciona, pero obliga a quien llama a entregar su valor y recibirlo de vuelta. Casi siempre una función solo necesita **mirar** un valor o **prestarlo** un rato: son los préstamos del 2.3 y del 2.4.
- `cargo clippy` avisa cuando una función recibe un `String` por valor y solo lo lee (`needless_pass_by_value`, en el grupo de avisos `pedantic`, que no viene activado). El lab 6.5 enseña a activarlos.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. ¿Cuántos `String` distintos tiene que haber al final? ¿Cuántos hay al empezar?
2. El compilador sugiere algo en su `help`. Úsalo.
</details>

<details><summary>Tarea 3</summary>

1. Los elementos de una tupla se evalúan de izquierda a derecha. ¿Qué pasó con `order` cuando Rust llega a `order.len()`?
2. Guarda el largo en una variable antes de armar la tupla.
</details>

<details><summary>Tarea 4</summary>

1. ¿Quién es el dueño de `order` dentro de la función? ¿Lo declaró como algo que cambia?
2. Un parámetro se puede declarar `mut`, igual que un `let`.
</details>

## 🎤 Autoevaluación
1. ¿Qué problema de la memoria del heap evita la regla «un solo dueño a la vez»?
2. En Python, `b = a` con una lista deja dos nombres para la misma lista. ¿Qué hace `let b = a;` con un `String` en Rust, y qué hace con un `u32`?
3. ¿Por qué `String` no puede ser `Copy`, si un `u32` sí lo es?
4. Un compañero arregla todo error de *move* agregando `.clone()`. ¿Qué le preguntas en la revisión de código?
5. En la tarea 4, ¿por qué el `mut` va en el parámetro y no lo decide quien llama a `mark_paid`?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.**

```rust
if order.is_empty() {
    item
} else {
    format!("{order}, {item}")
}
```

`format!` arma un `String` nuevo. Los dos parámetros se sueltan al terminar la función, salvo `item` cuando se devuelve: entonces se mueve hacia quien llamó.

**Tarea 2.** No compila:

```text
error[E0382]: use of moved value: `order`
  --> src\lib.rs:18:13
   |
17 | pub fn two_tickets(order: String) -> (String, String) {
   |                    ----- move occurs because `order` has type `String`, which does not implement the `Copy` trait
18 |     (order, order)
   |      -----  ^^^^^ value used here after move
   |      |
   |      value moved here
   |
help: consider cloning the value if the performance cost is acceptable
```

El primer `order` mueve el `String` a la tupla. Cuando Rust llega al segundo, `order` ya no es dueña de nada: sería un uso después de mover, y el compilador lo rechaza. Aquí sí hacen falta dos textos independientes, así que clonar es la respuesta correcta: `(order.clone(), order)`. Con un `u32` el mismo código compila, porque `(price, price)` hace dos copias.

**Tarea 3.** No compila:

```text
error[E0382]: borrow of moved value: `order`
  --> src\lib.rs:23:13
   |
23 |     (order, order.len())
   |      -----  ^^^^^ value borrowed here after move
   |      |
   |      value moved here
```

La tupla se arma de izquierda a derecha: primero `order` se mueve a la tupla, y después `.len()` intenta mirar un valor que ya se movió. *Borrowed* (prestado) es la palabra del 2.3 para «mirar sin ser dueño». El `help` vuelve a sugerir `.clone()`, que compila, pero copia todo el texto solo para medirlo. Cambiar el orden basta (las pruebas no detectan un `.clone()` de más, ni en esta tarea ni en la 4: esa regla la revisas tú, como en una revisión de código):

```rust
let length = order.len();
(order, length)
```

**Tarea 4.** No compila:

```text
error[E0596]: cannot borrow `order` as mutable, as it is not declared as mutable
  --> src\lib.rs:28:5
   |
28 |     order.push_str(" (pagado)");
   |     ^^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
27 | pub fn mark_paid(mut order: String) -> String {
   |                  +++
```

Un parámetro es una variable como cualquier `let`: inmutable salvo que diga `mut`. La firma `fn mark_paid(mut order: String)` no cambia nada para quien llama, que de todos modos entregó su `String`; solo permite que la función, ya dueña, lo modifique. Con ese `mut`, `push_str` agrega el texto al mismo `String`, sin crear otro.

**Autoevaluación.**
1. El *double free*: si dos variables fueran dueñas del mismo texto, las dos lo liberarían al terminar su alcance.
2. Con un `String`, lo mueve: `b` pasa a ser la dueña y `a` ya no se puede usar. Con un `u32`, lo copia: las dos quedan usables, cada una con su número.
3. Porque copiar los 24 bytes del stack de un `String` no copia sus letras del heap: quedarían dos dueños del mismo texto. Un `u32` vive entero en el stack, y copiarlo lo duplica por completo.
4. Si de verdad necesita dos copias independientes, o si basta con reordenar el código (tarea 3) o con prestar el valor (2.3). Cada clon copia datos en el heap.
5. Porque quien llama ya entregó la propiedad: lo que haga la función con su `String` es asunto de la nueva dueña. El `mut` es un detalle interno de la función, como el de un `let mut`.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
