# 🧩 2.4 · Préstamos que modifican

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Prestar un valor para que una función lo cambie, con `&mut`.
- Cambiar un número y cada elemento de un arreglo a través de una referencia mutable.
- Explicar la regla de los préstamos: muchos lectores o un solo escritor, nunca los dos a la vez.
- Leer los errores del *borrow checker* y saber cuánto dura un préstamo.

## 💡 Por qué importa
En el 2.3 una función podía mirar un valor prestado, pero no cambiarlo. Para cambiarlo, el 2.2 obligaba a entregarlo y recibirlo de vuelta. Un préstamo mutable resuelve eso: la función cambia el valor de quien llama, en su lugar. A cambio, Rust impone su regla más famosa. Es la regla que evita, al compilar, toda una familia de errores que en Python o JavaScript aparecen recién al correr, o que en un programa con varios hilos ni siquiera aparecen siempre.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/02-ownership-and-borrowing/04-mutable-references/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Préstamo mutable (*mutable reference*)
`&mut valor` presta un valor **para que lo cambien**. El tipo es `&mut T`, «referencia mutable a un `T`». Solo se puede prestar así lo que su dueño declaró con `let mut`: el dueño decide si su valor puede cambiar.

```rust
fn add_one(count: &mut u32) {
    *count += 1;
}

let mut visits: u32 = 0;
add_one(&mut visits);
add_one(&mut visits);   // visits vale 2: la función cambió el valor de quien llamó
```

La función no devuelve nada: el cambio queda en `visits`. En Python, una función que recibe una lista puede modificarla sin avisar; en Rust, el `&mut` en la firma y en la llamada lo dicen a la vista.

### Cambiar a través de la referencia
Para asignar u operar sobre el valor prestado, lo sigues con `*`, como en el 2.3: `*count += 1`, `*count = 0`. Los métodos, otra vez, siguen la referencia solos: con `name: &mut String`, `name.push_str("…")` cambia el `String` de quien lo prestó.

Para cambiar cada elemento de un arreglo, se recorre prestándolo como mutable: cada elemento llega como `&mut`.

```rust
let mut stock = [3, 0, 7];
for item in &mut stock {
    *item += 10;
}
// stock vale [13, 10, 17]
```

### La regla: muchos lectores o un solo escritor
En cualquier momento, un valor puede tener **o bien** cualquier cantidad de préstamos `&`, **o bien** un solo préstamo `&mut`. Nunca los dos a la vez, y nunca dos `&mut`.

¿Por qué? Si alguien lee un valor mientras otro lo cambia, quien lee puede ver un estado a medio cambiar. Si el valor es un `String` y el cambio lo hace crecer, sus letras pueden mudarse a otra parte del heap, y la referencia del lector quedaría colgando, como en el 2.3. Con un solo escritor y nadie más mirando, eso no puede pasar. Es la misma regla que, con hilos, evita las **carreras de datos** (*data races*), el tema del bloque 7.

```rust
let mut total: u32 = 0;
let r = &total;
let w = &mut total;   // error[E0502]: cannot borrow `total` as mutable because it is also borrowed as immutable
*w += 1;
println!("{r}");
```

### Cuánto dura un préstamo
El **borrow checker**, la parte del compilador que revisa los préstamos, no cuenta un préstamo hasta el final del bloque: lo cuenta hasta su **último uso**. Este código compila, porque `r` ya no se usa cuando nace `s`:

```rust
let mut total: u32 = 0;
let r = &mut total;
*r += 5;
let s = &total;     // r ya terminó: ahora se puede leer
println!("{s}");    // 5
```

## 📚 Documentación
- [The Rust Book, 4.2: References and Borrowing (Mutable References)](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#mutable-references)
- [Índice de errores: E0499](https://doc.rust-lang.org/error_codes/E0499.html), [E0502](https://doc.rust-lang.org/error_codes/E0502.html) y [E0596](https://doc.rust-lang.org/error_codes/E0596.html)
- [The Rustonomicon: References](https://doc.rust-lang.org/nomicon/references.html), para la regla en detalle.

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) lleva la caja de un puesto de feria, con los montos en céntimos. Cada función recibe un préstamo mutable y cambia el valor de quien llama, sin devolver nada. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué cambia | Tarea |
|---|---|---|
| `add_sale` | Suma una venta al total del día | 1 |
| `add_note` | Agrega una nota al registro del día | 2 |
| `apply_discount` | Baja cada precio de una lista en un porcentaje | 3 |
| `transfer` | Pasa dinero de una caja a otra | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`. Cada prueba presta un valor con `&mut` y después revisa cómo quedó.

## ✅ Tareas

### Tarea 1 · Sumar una venta
`add_sale` suma `amount` al total del día, que recibe como `&mut u32`.

- [ ] Escribe el cuerpo como `total += amount;` y corre `cargo test task1`.
- [ ] Lee el error, incluido el `help`, y deja una versión que compile y pase la prueba.

**Validado por:** `task1_add_sales_to_the_total`

### Tarea 2 · Una nota en el registro
`add_note` agrega una nota al final del registro, separada por `"; "`. Un registro vacío pasa a ser solo la nota. `push_str` acepta la nota prestada tal como llega: `log.push_str(note)`.

🔮 **Predict first:** si la firma dice `log: &String` en vez de `log: &mut String`, ¿qué pasa al llamar a `log.push_str(…)`? Elige: funciona, porque el dueño declaró `let mut log` · no compila · compila, pero el registro no cambia.

- [ ] Cambia la firma a `log: &String`, escribe el cuerpo y corre `cargo test task2`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Vuelve a `log: &mut String` y deja un cuerpo que pase la prueba.

**Validado por:** `task2_add_notes_to_the_log`

### Tarea 3 · Descuento en toda la lista
`apply_discount` baja cada uno de los 4 precios en `percent` por ciento, redondeando hacia abajo al céntimo: 99 céntimos con 10 % quedan en 89.

- [ ] Recorre `prices` con `for` y cambia cada precio a través de su referencia.
- [ ] Corre `cargo test task3`. Si el compilador se queja de los tipos, lee de qué tipo es cada elemento del recorrido.

**Validado por:** `task3_discount_every_price`

### Tarea 4 · De una caja a otra
`transfer` pasa `amount` de la caja `from` a la caja `to`. Si `from` tiene menos, pasa todo lo que tiene, y nada más.

- [ ] Escribe el cuerpo y corre `cargo test task4` hasta que pase.

🔮 **Predict first:** ¿qué pasa si alguien pasa la misma caja como origen y destino, `transfer(&mut cash, &mut cash, 10)`? Elige: no cambia nada · no compila · el programa se detiene.

- [ ] Agrega temporalmente al final de `lib.rs` una función que lo haga, y corre `cargo test task4`:

  ```rust
  pub fn self_transfer() {
      let mut cash: u32 = 100;
      transfer(&mut cash, &mut cash, 10);
  }
  ```

- [ ] Compara lo que muestra con tu predicción, y borra `self_transfer`.

**Validado por:** `task4_transfer_between_boxes`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `&mut valor` | Presta `valor` para que lo cambien; `valor` tiene que ser `let mut` |
| `&mut T` | El tipo «referencia mutable a un `T`» |
| `*r = x` y `*r += x` | Cambia el valor al que apunta `r` |
| `for x in &mut arreglo` | Recorre el arreglo prestando cada elemento como `&mut` |

## 💼 En proyectos reales
- Una función que recibe `&mut` dice en su firma «voy a cambiar esto». En una revisión de código es lo primero que se mira: una función que solo lee no debería pedir `&mut`, y una que cambia algo sin pedirlo no compila.
- Muchas funciones de la biblioteca estándar siguen este modelo, como `push_str` en este lab: reciben `&mut self` y cambian el valor en su lugar, en vez de devolver uno nuevo. Cambiar en el lugar evita pedir memoria nueva al heap.
- La regla de un solo escritor es la que permite, en el bloque 7, compartir datos entre hilos sin carreras: el compilador rechaza el mismo error que en otros lenguajes hay que cazar con herramientas especiales al correr.
- Como en el 2.3, `cargo clippy` avisa `writing &String instead of &str` en `add_note`. Se resuelve en el 2.5.

## 🆘 Pistas
<details><summary>Tarea 3</summary>

1. Dentro del `for`, ¿`price` es un `u32` o un `&mut u32`?
2. Lee el precio con `*price` y asígnalo con `*price = …`.
</details>

<details><summary>Tarea 4</summary>

1. ¿Qué pasa con un `u32` si le restas más de lo que tiene? Lo viste en el 1.2.
2. Calcula primero cuánto se mueve de verdad, con un `if` como expresión, y usa ese valor en las dos cajas.
</details>

## 🎤 Autoevaluación
1. ¿Por qué no basta con que el dueño haya declarado `let mut` para que una función con un `&` pueda cambiar su valor?
2. Explica con un ejemplo qué podría salir mal si Rust permitiera leer un `String` mientras otra parte del código le agrega texto.
3. ¿Por qué `transfer(&mut cash, &mut cash, 10)` no compila, si en este caso el resultado sería el mismo saldo?
4. Un compañero dice que un préstamo dura hasta el final del bloque. Muéstrale un ejemplo que compila y que lo contradice.
5. ¿Cuándo preferirías una función que recibe `&mut String` y cuándo una que recibe `&String` y devuelve un `String` nuevo?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** `total += amount;` no compila: `error[E0368]: binary assignment operation += cannot be applied to type &mut u32`, y el `help` propone `*total += amount;`. `total` es la referencia, no el número: `+=` va sobre el valor al que apunta.

**Tarea 2.** No compila:

```text
error[E0596]: cannot borrow `*log` as mutable, as it is behind a `&` reference
   |
   |         log.push_str("; ");
   |         ^^^ `log` is a `&` reference, so it cannot be borrowed as mutable
```

Que el dueño haya declarado `let mut log` no alcanza: lo que la función recibió es un préstamo de solo lectura, y a través de un `&` nada se cambia. El dueño elige qué clase de préstamo da, y la firma dice cuál pide. Con `&mut String`:

```rust
if !log.is_empty() {
    log.push_str("; ");
}
log.push_str(note);
```

Sin el `if`, el primer registro empieza con el separador: `left: "; abrimos a las 8"`.

**Tarea 3.** Dentro del `for`, `price` es un `&mut u32`. `price = price * …` da `error[E0369]: cannot multiply &mut u32 by u32`:

```rust
for price in prices {
    *price = *price * (100 - percent) / 100;
}
```

Multiplicar antes de dividir conserva la precisión: 99 × 90 / 100 = 89 con la división entera del 1.2.

**Tarea 4.** No compila:

```text
error[E0499]: cannot borrow `cash` as mutable more than once at a time
   |
   |     transfer(&mut cash, &mut cash, 10);
   |     -------- ---------  ^^^^^^^^^ second mutable borrow occurs here
   |     |        |
   |     |        first mutable borrow occurs here
   |     first borrow later used by call
```

Dos `&mut` al mismo valor rompen la regla, aunque en este caso el resultado fuera inofensivo. El compilador no ejecuta tu código para ver si sale bien: revisa la regla, que vale para cualquier cuerpo que `transfer` pueda tener. Dentro de `transfer`, el compilador da por hecho que `from` y `to` son cajas distintas, y eso es lo que le permite optimizar sin riesgos.

```rust
let moved = if *from < amount { *from } else { amount };
*from -= moved;
*to += moved;
```

Sin el tope, la prueba se detiene con `attempt to subtract with overflow` al pedir 2500 de una caja con 2000.

**Autoevaluación.**
1. Porque la función solo tiene lo que recibió: un préstamo de solo lectura. El `let mut` dice que el dueño puede cambiar su valor, no que cualquiera a quien se lo presta pueda hacerlo.
2. Quien lee podría tener una referencia a las letras en el heap; al agregar texto, el `String` puede mudar sus letras a un espacio más grande y liberar el viejo. La referencia del lector quedaría apuntando a memoria liberada.
3. Porque el compilador revisa la regla, no el resultado: dos `&mut` al mismo valor nunca se permiten, sin importar qué haga la función.
4. `let r = &mut total; *r += 5; let s = &total;` compila: el préstamo de `r` termina en su último uso, antes de que nazca `s`.
5. `&mut String` cuando quien llama quiere su mismo texto cambiado y no necesita el original. `&String` y un `String` nuevo cuando necesita conservar el original sin cambios.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
