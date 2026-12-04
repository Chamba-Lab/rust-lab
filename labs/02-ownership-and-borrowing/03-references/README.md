# 🧩 2.3 · Referencias y préstamos

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Prestar un valor a una función con `&` sin perder la propiedad.
- Leer un valor a través de una referencia, y seguirla con `*` cuando hace falta el valor mismo.
- Recorrer un arreglo prestado sin moverlo.
- Explicar qué es una referencia colgante y por qué Rust no la deja compilar.

## 💡 Por qué importa
En el 2.2, para que una función leyera un pedido había que dárselo y recibirlo de vuelta, y medir su largo obligaba a reordenar el código. Casi ninguna función necesita ser dueña de lo que recibe: solo necesita mirarlo un rato. Eso es un **préstamo**, la herramienta que más vas a usar en Rust, y la que el *borrow checker* (el revisor de préstamos del compilador) vigila en cada línea.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/02-ownership-and-borrowing/03-references/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Prestar un valor (*borrowing*)
Una biblioteca presta un libro: quien lo recibe lo lee y lo devuelve, y el libro sigue siendo de la biblioteca. En Rust, `&valor` crea una **referencia** (*reference*) a `valor`: un acceso para leerlo, sin ser su dueño. Crear una referencia se llama **tomar prestado** (*borrow*).

```rust
fn count_bytes(text: &String) -> usize {
    text.len()
}

let title = String::from("Aura");
let size = count_bytes(&title);   // se presta title; la función recibe un &String
println!("{title} tiene {size} bytes");   // title sigue siendo de quien llamó
```

El tipo `&String` se lee «referencia a un `String`». Cuando la función termina, la referencia desaparece, pero el `String` no se suelta: su dueño sigue siendo `title`. Por dentro, una referencia es solo una dirección de memoria, así que prestar no copia nada del heap.

### Usar lo que se prestó
Los métodos se llaman igual a través de una referencia: `text.len()` funciona tanto si `text` es un `String` como si es un `&String`, porque Rust sigue la referencia por ti. Lo mismo vale al recorrer un arreglo prestado: `for item in &arreglo` (o un parámetro `shelf: &[String; 5]` recorrido con `for item in shelf`) presta cada elemento, y cada `item` es una referencia.

Para obtener el valor al que apunta una referencia, la sigues con `*`, el operador de **desreferencia** (*dereference*):

```rust
let price: u32 = 120;
let r: &u32 = &price;
let copy: u32 = *r;   // 120: el valor al que apunta r
```

### Muchos préstamos a la vez
Un mismo valor puede prestarse a varios lectores a la vez: `&title` dos veces en la misma llamada es válido. Como nadie puede cambiar el valor a través de un `&`, leerlo desde varios lados no tiene riesgo. Cambiar un valor prestado es el tema del 2.4.

### Referencias colgantes (*dangling references*)
En C, una función puede devolver la dirección de una variable local. Al terminar la función, esa variable se libera, y quien recibió la dirección apunta a memoria que ya no le pertenece a nadie: una **referencia colgante**. Rust garantiza que una referencia **nunca vive más que el valor al que apunta**, y lo revisa al compilar.

## 📚 Documentación
- [The Rust Book, 4.2: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Rust Reference: Borrow operators](https://doc.rust-lang.org/reference/expressions/operator-expr.html#borrow-operators) y [dereference operator](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-dereference-operator)
- [Índice de errores: E0515](https://doc.rust-lang.org/error_codes/E0515.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) maneja el catálogo de una biblioteca de barrio. Cada función toma prestado lo que recibe: lo lee y no devuelve nada de eso, y quien llama sigue siendo el dueño. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `title_length` | Cuántos bytes tiene un título | 1 |
| `is_long_loan` | Si un préstamo de tantos días es largo | 2 |
| `count_long_titles` | Cuántos títulos de un estante tienen un largo mínimo | 3 |
| `shelf_label` | La etiqueta de un estante, como `"B-12"` | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`. Fíjate que cada prueba presta sus valores con `&` y después los vuelve a usar: si una función se quedara con ellos, la prueba no compilaría.

## ✅ Tareas

### Tarea 1 · El largo de un título prestado
`title_length` devuelve cuántos bytes tiene el título que recibe prestado. Es la tarea 3 del 2.2 sin el problema del orden: la función no es dueña del título.

- [ ] Escribe el cuerpo y corre `cargo test task1`.
- [ ] Compara con la tarea 3 del 2.2: ¿por qué aquí no hace falta guardar el largo antes?

**Validado por:** `task1_length_of_a_borrowed_title`

### Tarea 2 · ¿Préstamo largo?
Un préstamo es largo si dura **más de** 14 días. `is_long_loan` recibe los días como `&u32`.

🔮 **Predict first:** si el cuerpo es `days > 14`, ¿compila? Elige: sí, Rust sigue la referencia solo, como con los métodos · no.

- [ ] Escribe ese cuerpo y corre `cargo test task2`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que compile y pase la prueba.

**Validado por:** `task2_long_loans`

### Tarea 3 · Títulos largos de un estante
Un estante tiene 5 títulos. `count_long_titles` recibe el estante prestado y cuenta cuántos títulos tienen **al menos** `min_length` bytes.

- [ ] Recorre el estante con `for` y cuenta los títulos que cumplen.
- [ ] Corre `cargo test task3`. La prueba presta el mismo estante tres veces: si tu función lo moviera, no compilaría.

**Validado por:** `task3_count_long_titles_on_a_shelf`

### Tarea 4 · La etiqueta de un estante
`shelf_label` arma la etiqueta con la sección, un guion y el número: `"B"` y `12` dan `"B-12"`.

🔮 **Predict first:** si cambias la firma a `-> &String` y el cuerpo a `let label = format!("{section}-{number}");` seguido de `&label`, ¿qué pasa? Elige: devuelve la etiqueta, igual que antes · no compila · el programa se detiene al llamarla.

- [ ] Haz ese cambio y corre `cargo test task4`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Vuelve a la firma `-> String` y deja un cuerpo que pase la prueba.

**Validado por:** `task4_label_of_a_shelf`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `&valor` | Crea una referencia a `valor`: lo presta sin mover |
| `&T` | El tipo «referencia a un `T`» |
| `*referencia` | El valor al que apunta la referencia |
| `for x in &arreglo` | Recorre el arreglo prestando cada elemento |

## 💼 En proyectos reales
- `cargo clippy` avisa en este lab `writing &String instead of &str involves a new object where a slice will do`. Un equipo escribe `&str` en vez de `&String` en los parámetros, porque acepta más tipos de texto. El lab 2.5 explica qué es `&str`; aquí `&String` mantiene un solo tipo de texto nuevo por vez.
- La regla del equipo es la del lab: una función toma prestado lo que solo lee, y pide la propiedad solo si va a guardar el valor o a devolverlo transformado. Esa decisión se nota en la firma, sin leer el cuerpo.
- Las referencias colgantes y el uso después de liberar están entre los errores de seguridad más comunes en C y C++ (ver el 2.1). Que Rust los rechace al compilar es una de las razones por las que proyectos como Android y el kernel de Linux aceptan código en Rust.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. ¿De qué tipo es `days`? ¿Y `14`? ¿Se comparan dos tipos distintos en Rust?
2. Revisa en Conceptos cómo se obtiene el valor al que apunta una referencia.
</details>

<details><summary>Tarea 4</summary>

1. ¿Quién es el dueño de `label`? ¿Cuándo termina su alcance?
2. Devolver el `String` entero mueve la propiedad a quien llama, y no queda nada colgando.
</details>

## 🎤 Autoevaluación
1. ¿Qué diferencia hay entre `fn f(text: String)` y `fn f(text: &String)` para quien llama a `f`?
2. ¿Por qué prestar un `String` de un millón de letras no cuesta más que prestar uno de cuatro?
3. ¿Por qué `title.len()` funciona sobre un `&String` sin escribir `*`, pero `days > 14` no funciona sobre un `&u32`?
4. En C, una función que devuelve la dirección de una variable local compila. ¿Qué pasa al usar esa dirección, y qué hace Rust en el mismo caso?
5. ¿Por qué Rust permite varios préstamos `&` de un mismo valor a la vez?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** `title.len()`. En el 2.2 la tupla movía el título antes de medirlo; aquí la función solo tiene una referencia, y no hay nada que mover.

**Tarea 2.** No compila:

```text
error[E0308]: mismatched types
  --> src\lib.rs:17:12
   |
17 |     days > 14
   |            ^^ expected `&u32`, found integer
   |
help: consider dereferencing the borrow
   |
17 |     *days > 14
   |     +
```

Rust sigue la referencia solo para llamar métodos. Una comparación como `>` o `==` exige el mismo tipo a los dos lados, y `days` es un `&u32`, no un `u32`. `*days > 14` compara el número al que apunta. La aritmética es más permisiva: `days + 1` sí compila con un `&u32`, porque la biblioteca estándar define la suma para ese caso; no lo hace para `&mut u32`, como verás en el 2.4. Con `>=` en vez de `>`, la prueba falla en el borde: `assertion failed: !is_long_loan(&days)`, porque 14 días no es un préstamo largo.

**Tarea 3.**

```rust
let mut count = 0;
for title in shelf {
    if title.len() >= min_length {
        count += 1;
    }
}
count
```

Como `shelf` es un `&[String; 5]`, el `for` presta cada título: `title` es un `&String`. Con `>` en lugar de `>=`, «Ficciones» (9 bytes) deja de contar para el mínimo de 9: `left: 2, right: 3`.

**Tarea 4.** No compila:

```text
error[E0515]: cannot return reference to local variable `label`
   |
   |     &label
   |     ^^^^^^ returns a reference to data owned by the current function
```

`label` es dueña de la etiqueta, y su alcance termina con la función: ahí Rust la suelta. Una referencia a ella quedaría colgando, apuntando a memoria ya liberada. El compilador lo rechaza antes de que exista el programa. La solución es devolver el `String` mismo, que mueve la propiedad a quien llama: `format!("{section}-{number}")` con la firma `-> String`.

**Autoevaluación.**
1. Con `String`, quien llama entrega su valor y ya no puede usarlo después. Con `&String`, lo presta y lo sigue teniendo.
2. Porque una referencia es solo una dirección de memoria, del mismo tamaño siempre. Prestar no copia las letras.
3. Para llamar métodos, Rust sigue la referencia automáticamente. Las comparaciones exigen el mismo tipo a los dos lados, y `&u32` no es `u32`: hay que desreferenciar con `*`. La suma y la resta sí aceptan un `&u32`, pero no un `&mut u32`.
4. En C la dirección apunta a memoria liberada: el programa puede leer basura, fallar o funcionar por casualidad. Rust no compila ese código (`E0515`).
5. Porque nadie puede cambiar un valor a través de un `&`. Muchos lectores a la vez no pueden pisarse.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
