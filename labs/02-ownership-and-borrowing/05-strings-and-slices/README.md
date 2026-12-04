# 🧩 2.5 · Textos y porciones

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Prestar una parte de un arreglo o de un texto con una porción (*slice*), sin copiarla.
- Escribir funciones que acepten listas de cualquier largo con `&[T]`.
- Elegir entre `String` y `&str` en una firma, y convertir de uno al otro.
- Contar y cortar texto por caracteres, y explicar por qué un texto no se indexa con un número.

## 💡 Por qué importa
El 1.P tuvo que fijar las secciones en 10 alumnos, y el 2.3 y el 2.4 dejaron un aviso de Clippy sobre `&String`. Las dos cosas se resuelven con porciones. Además, los textos en español tienen tildes y eñes, y ahí está una de las trampas más comunes para quien viene de Python: en Rust, el largo de un texto y la forma de cortarlo no son lo que parecen.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/02-ownership-and-borrowing/05-strings-and-slices/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Porciones (*slices*)
A veces una función necesita solo una parte de un arreglo, o un arreglo de cualquier largo. Una **porción** (*slice*) es un préstamo de una parte contigua de una secuencia: se escribe con un rango entre corchetes, y su tipo `&[T]` no dice el largo.

```rust
let section = [14, 8, 11, 17, 10];
let middle: &[u32] = &section[1..4];   // 8, 11 y 17: un préstamo, nada se copia
let all: &[u32] = &section;            // el arreglo entero, como porción
let count = middle.len();              // 3
```

`[..3]` va desde el inicio y `[2..]` hasta el final. Una porción se recorre con `for` y se indexa como un arreglo. Por dentro guarda una dirección y un largo: por eso no necesita saber el largo al compilar, y una función con un parámetro `&[u32]` acepta un arreglo de 3, de 10 o de 0 elementos.

### Porciones de texto: `&str`
Un `&str` es una porción de texto. Los textos entre comillas, como `"hola"`, ya son `&str`: están guardados dentro del programa, y tu código solo los presta. Además, un `&String` se convierte solo en `&str` cuando se lo pasas a una función que pide `&str`; por eso el `push_str` del 2.4 aceptó la nota prestada.

| | `String` | `&str` |
|---|---|---|
| Qué es | Un texto con dueño, en el heap | Un préstamo de un texto, o de una parte |
| Puede crecer | Sí, con `push_str` y `push` | No |
| De uno al otro | `&texto` o `&texto[..n]` da un `&str` | `.to_string()` o `String::from(…)` da un `String` nuevo |

Una función que solo lee texto pide `&str`: así acepta un `String` prestado, una parte de uno o un texto entre comillas.

### UTF-8 y caracteres
Rust guarda todo texto en **UTF-8**, la codificación de casi toda la web. Un texto no se indexa con un número: `text[0]` no compila (`the type str cannot be indexed by {integer}`). Para recorrer un texto carácter por carácter, usas `.chars()` en un `for`; cada elemento es un `char` (el tipo de una letra, del 1.2), que se agrega a un `String` con `push`:

```rust
let mut copy = String::new();
for c in "ñandú".chars() {
    copy.push(c);
}
```

Para buscar un carácter simple como el espacio, también puedes recorrer los bytes del texto: `text.as_bytes()` da un `&[u8]`, y `b' '` es el byte del espacio.

## 📚 Documentación
- [The Rust Book, 4.3: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [The Rust Book, 8.2: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [El tipo `str`](https://doc.rust-lang.org/std/primitive.str.html) y [el tipo `slice`](https://doc.rust-lang.org/std/primitive.slice.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es parte de la app de mensajes de un colegio. Cada función toma prestada una porción, `&str` o `&[u32]`, así que acepta un valor entero o solo una parte. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `first_word` | La primera palabra de un mensaje, como porción del mismo mensaje | 1 |
| `average` | El promedio de cualquier cantidad de notas | 2 |
| `char_count` | Cuántos caracteres tiene un mensaje | 3 |
| `preview` | El inicio de un mensaje para la vista previa de una notificación | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · La primera palabra
`first_word` devuelve todo lo que está antes del primer espacio, como una porción del mismo texto: `"hola a todos"` da `"hola"`. Un mensaje sin espacios es una sola palabra.

- [ ] Recorre los bytes de `text` por posición. En el primer espacio, devuelve la porción hasta esa posición; si no hay ninguno, devuelve `text` entero.
- [ ] Corre `cargo test task1`.

🔮 **Predict first:** la palabra que devuelves es un préstamo del mensaje. ¿Qué pasa si el mensaje se vacía con `clear()` mientras la palabra todavía se usa? Elige: la palabra queda vacía · la palabra conserva su texto · no compila.

- [ ] Agrega temporalmente al final de `lib.rs` esta función, y corre `cargo test task1`:

  ```rust
  pub fn clear_after_first_word() -> usize {
      let mut message = String::from("hola a todos");
      let word = first_word(&message);
      message.clear();
      word.len()
  }
  ```

- [ ] Compara lo que muestra con tu predicción, y borra la función.

**Validado por:** `task1_first_word_of_a_message`

### Tarea 2 · Un promedio de cualquier largo
`average` recibe las notas como `&[u32]` y devuelve su promedio con decimales. Sin notas, el promedio es `0.0`. La prueba le pasa un arreglo de 3, uno de 10, una parte de ese arreglo y una porción vacía.

- [ ] Escribe el cuerpo, recorriendo la porción con `for`.
- [ ] Corre `cargo test task2`. Si el mensaje dice `pero salió NaN`, revisa qué pasa al dividir entre una porción vacía.

**Validado por:** `task2_average_of_any_number_of_grades`

### Tarea 3 · Contar caracteres
`char_count` devuelve cuántos caracteres tiene un mensaje, como los contaría una persona: `"Ñandú"` tiene 5.

🔮 **Predict first:** ¿qué devuelve `"Ñandú".len()`? Elige: 5 · 7 · no compila.

- [ ] Escribe `text.len()` como cuerpo y corre `cargo test task3`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que cuente caracteres.

**Validado por:** `task3_count_characters`

### Tarea 4 · La vista previa
Una notificación muestra solo los primeros `max_chars` caracteres de un mensaje: `"Mañana hay examen"` con 3 da `"Mañ"`. Si el mensaje es más corto, va entero.

🔮 **Predict first:** si el cuerpo es `message[..max_chars].to_string()`, ¿qué pasa con `"Mañana hay examen"` y 3? Elige: devuelve `"Mañ"` · devuelve `"Ma"` · no compila · el programa se detiene.

- [ ] Escribe ese cuerpo y corre `cargo test task4`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que arme el resultado carácter por carácter.

**Validado por:** `task4_preview_of_a_message`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `&a[i..j]`, `&a[..j]`, `&a[i..]` | Una porción de `a`, desde `i` hasta antes de `j` |
| `&[T]` | El tipo de una porción de elementos `T`, de cualquier largo |
| `&str` | El tipo de una porción de texto |
| `texto.chars()` | Recorre el texto carácter por carácter |
| `texto.as_bytes()` | El texto como porción de bytes, `&[u8]` |
| `b' '` | El byte de un carácter simple, de tipo `u8` |
| `s.push(c)` | Agrega un `char` al final de un `String` |
| `texto.to_string()` | Un `String` nuevo con una copia del texto |

## 💼 En proyectos reales
- Los avisos `ptr_arg` del 2.3 y del 2.4 se resuelven escribiendo `&str` en vez de `&String`: la función acepta más tipos de texto y no pierde nada. Lo mismo vale para `&[T]` en vez de `&[T; N]` cuando el largo no importa.
- Cortar texto con un rango de bytes, como en la tarea 4, es un error clásico que solo aparece con usuarios que escriben tildes, eñes o emojis. Si tus pruebas usan solo texto sin tildes, no lo vas a ver: incluye siempre datos como los de este lab.
- «Carácter» tiene varios sentidos. `.chars()` cuenta valores de Unicode, y algunas letras que una persona ve como una sola, como ciertos emojis o letras con un acento combinado, son varios `char`. Para cortar texto como lo ve una persona, los equipos usan una biblioteca de *grapheme clusters*, que el bloque 6 permite agregar.

## 🆘 Pistas
<details><summary>Tarea 1</summary>

1. ¿Cómo recorrías un arreglo por posición en el 1.5? Con `as_bytes()` el texto se vuelve un arreglo de bytes.
2. Cuando encuentres `b' '` en la posición `i`, devuelve `&text[..i]`.
</details>

<details><summary>Tarea 3</summary>

1. ¿Qué recorre `.chars()`?
2. Cuenta las vueltas de un `for` sobre `text.chars()`.
</details>

<details><summary>Tarea 4</summary>

1. Recorre con `.chars()` y agrega cada carácter a un `String` nuevo con `push`.
2. Para cuando ya agregaste `max_chars` caracteres.
</details>

## 🎤 Autoevaluación
1. ¿Por qué una función con un parámetro `&[u32]` acepta un arreglo de cualquier largo, y una con `[u32; 10]` no?
2. ¿Cuándo una función debería pedir `&str` y cuándo `String`?
3. ¿Por qué `text[0]` no compila en Rust, si en Python `text[0]` da la primera letra?
4. En la tarea 1, ¿qué error del 2.4 evita que la palabra quede apuntando a un texto borrado?
5. Tus pruebas de una función de texto pasan todas. ¿Qué dato agregarías antes de confiar en ella?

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
let bytes = text.as_bytes();
for i in 0..bytes.len() {
    if bytes[i] == b' ' {
        return &text[..i];
    }
}
text
```

Aquí el índice sirve para dos cosas, leer el byte y cortar el texto, así que Clippy no avisa como en el 1.5. Cortar en un espacio es seguro: el espacio ocupa un byte, y antes de él siempre termina un carácter completo.

`clear_after_first_word` no compila:

```text
error[E0502]: cannot borrow `message` as mutable because it is also borrowed as immutable
   |
   |     let word = first_word(&message);
   |                           -------- immutable borrow occurs here
   |     message.clear();
   |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
   |     word.len()
   |     ---- immutable borrow later used here
```

`word` es un préstamo de `message`, y `clear()` necesita un préstamo mutable: la regla del 2.4. Sin ella, `word` apuntaría a letras borradas. El compilador sabe que la porción viene de `message` porque la firma devuelve un `&str` sacado del `&str` que recibe; el lab 5.3 explica cómo lo deduce.

**Tarea 2.** Sin el caso vacío, la porción vacía da `se esperaba 0, pero salió NaN`: 0 / 0 en `f64` es `NaN` (*not a number*), y `NaN` no es igual a nada, ni a sí mismo.

```rust
if grades.is_empty() {
    return 0.0;
}
let mut sum = 0;
for grade in grades {
    sum += grade;
}
sum as f64 / grades.len() as f64
```

Cada `grade` es un `&u32`, y `sum += grade` compila igual: la suma acepta una referencia a un número a la derecha (2.3). Las comparaciones no: ahí sigue haciendo falta `*`.

**Tarea 3.** `"Ñandú".len()` devuelve 7:

```text
assertion `left == right` failed
  left: 7
 right: 5
```

`.len()` cuenta **bytes**, no caracteres. En UTF-8 las letras del inglés ocupan un byte, pero la `Ñ` y la `ú` ocupan dos cada una: 2 + 1 + 1 + 1 + 2 = 7. Por eso un texto no se indexa con un número: `text[1]` tendría que elegir entre el segundo byte, que puede ser la mitad de una letra, y el segundo carácter, que obliga a recorrer el texto desde el principio. Rust no elige por ti. Contando las vueltas de `for _ in text.chars()`, la prueba pasa.

**Tarea 4.** El programa se detiene:

```text
thread 'task4_preview_of_a_message' (…) panicked at src\lib.rs:30:12:
end byte index 3 is not a char boundary; it is inside 'ñ' (bytes 2..4 of string)
```

Los rangos de un `&str` son de bytes. El byte 3 cae en medio de la `ñ`, que ocupa los bytes 2 y 3, y una porción que corta una letra a la mitad no sería UTF-8 válido. Rust se detiene en vez de devolver un texto roto. Armando el resultado con `.chars()`:

```rust
let mut result = String::new();
let mut left = max_chars;
for c in message.chars() {
    if left == 0 {
        break;
    }
    result.push(c);
    left -= 1;
}
result
```

**Autoevaluación.**
1. Porque una porción guarda su largo junto a la dirección, al correr. `[u32; 10]` tiene el largo en el tipo, y un arreglo de otro largo es otro tipo.
2. `&str` cuando solo lee el texto; `String` cuando necesita quedarse con él, por ejemplo para guardarlo o devolverlo cambiado.
3. Porque en UTF-8 un carácter puede ocupar de 1 a 4 bytes: un índice numérico tendría que elegir entre bytes y caracteres, y cualquiera de las dos opciones sorprende a alguien. Python guarda el texto de otra forma y acepta ese costo.
4. El de pedir un préstamo mutable (`clear`) mientras sigue vivo uno inmutable (`word`): `E0502`.
5. Texto con tildes, eñes y emojis, y un texto vacío. Son los datos que separan bytes de caracteres.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
