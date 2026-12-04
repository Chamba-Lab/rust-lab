# 🧩 1.5 · Tuplas y arreglos

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Devolver varios valores juntos en una tupla y separarlos al recibirlos (*destructuring*).
- Guardar una cantidad fija de valores del mismo tipo en un arreglo y recorrerlo con `for`.
- Leer un elemento por su posición con un índice `usize`, y explicar qué pasa cuando la posición no existe.
- Recorrer un arreglo por posición con `.len()` para saber dónde está un valor.

## 💡 Por qué importa
Hasta aquí cada función devolvió un solo número. Los datos reales vienen agrupados: soles y céntimos, las ventas de cada día de la semana, el mejor día y cuánto se vendió. Rust tiene dos formas básicas de agruparlos. Se parecen a las tuplas y las listas de Python, con una diferencia clave: el tamaño es parte del tipo.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/01-first-steps/05-tuples-and-arrays/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Tuplas (*tuples*)
A veces una función tiene que devolver dos cosas, como un precio en soles y en céntimos. Una **tupla** agrupa una cantidad fija de valores, que pueden ser de tipos distintos. Se escribe entre paréntesis, y su tipo es la lista de tipos de sus partes:

```rust
let price: (u32, u32) = (12, 50);
let order: (u32, f64, bool) = (2, 7.5, true);
let soles = price.0; // 12: las partes se numeran desde 0
```

Es como una tupla de Python, y como ella no cambia de tamaño. El `()` del 1.3, el tipo unidad, es justamente la tupla vacía.

### Desestructurar (*destructuring*)
En vez de leer `.0` y `.1`, puedes separar una tupla en variables con nombre en un solo `let`, como `soles, cents = price` en Python:

```rust
let (soles, cents) = price; // soles = 12, cents = 50
let (mut best, mut count) = (0, 1);
```

Cada nombre puede llevar su propio `mut`.

### Arreglos (*arrays*)
Para las ventas de los 7 días de la semana no quieres 7 variables. Un **arreglo** guarda una cantidad fija de valores **del mismo tipo**. Su tipo dice cuál es el tipo de cada elemento y cuántos hay: `[u32; 7]` son siete `u32`. Ese número no cambia: un arreglo no crece ni se achica. La lista que crece, `Vec`, es del lab 4.3.

```rust
let temps = [18, 21, 19];      // [i32; 3]
let week: [u32; 7] = [0; 7];   // siete ceros
let count = temps.len();       // 3

let mut sum = 0;
for t in temps {
    sum += t;                  // 18, luego 21, luego 19
}
```

`[valor; n]` crea un arreglo de `n` copias de `valor`, y `.len()` dice cuántos elementos tiene. `for` recorre un arreglo elemento por elemento, como un `for` de Python sobre una lista.

### Índices y el tipo `usize`
Para leer un solo elemento, usas su **índice**, su posición, entre corchetes. Como en Python, el primero es el 0:

```rust
let first = temps[0];   // 18
let i: usize = 2;
let third = temps[i];   // 19
```

Un índice es siempre un **`usize`**: un entero sin signo del tamaño de una dirección de memoria (64 bits en una computadora actual), el tipo que Rust usa para posiciones y tamaños. `.len()` también devuelve un `usize`. Indexar con un `u32` no compila: `the type [{integer}] cannot be indexed by u32`. Para recorrer por posición, cuando necesitas saber en qué índice estás, usas un rango: `for i in 0..temps.len() { … }`.

## 📚 Documentación
- [The Rust Book, 3.2: Data Types (Compound Types)](https://doc.rust-lang.org/book/ch03-02-data-types.html#compound-types)
- [The Rust Reference: Tuple types](https://doc.rust-lang.org/reference/types/tuple.html)
- [The Rust Reference: Array and index expressions](https://doc.rust-lang.org/reference/expressions/array-expr.html)
- [El tipo `usize`](https://doc.rust-lang.org/std/primitive.usize.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) analiza las ventas de un puesto de jugos, en céntimos. Una semana es un `[u32; 7]`: el índice 0 es el lunes y el 6 es el domingo. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `split_soles` | Un monto separado en soles y céntimos | 1 |
| `weekly_total` | El total vendido en la semana | 2 |
| `sales_on_day` | Lo vendido un día, contando los días desde 1 | 3 |
| `best_day` | El mejor día de la semana y cuánto se vendió | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`. Las pruebas usan una semana de ejemplo, `WEEK`, al inicio del archivo.

## ✅ Tareas

### Tarea 1 · Soles y céntimos
`split_soles` separa un monto en céntimos en soles enteros y los céntimos que sobran: 1250 céntimos son 12 soles con 50 céntimos, y devuelve `(12, 50)`.

- [ ] Devuelve una tupla con las dos partes. La división entera del 1.2 da los soles, y el resto de esa división, que en Rust se escribe `%` como en Python (`250 % 100` es 50), da los céntimos.
- [ ] Corre `cargo test task1`. Mira en la prueba cómo separa la tupla que devuelves en `soles` y `cents`.

**Validado por:** `task1_split_into_soles_and_cents`

### Tarea 2 · El total de la semana
`weekly_total` suma las ventas de los 7 días.

- [ ] Recorre `sales` con un `for` y acumula la suma.
- [ ] Corre `cargo test task2`.

**Validado por:** `task2_total_of_the_week`

### Tarea 3 · Las ventas de un día
La dueña cuenta los días como cualquier persona: el lunes es el día 1 y el domingo el día 7. `sales_on_day` recibe ese número y devuelve lo vendido ese día.

🔮 **Predict first:** si el cuerpo de `sales_on_day` es `sales[day]`, ¿qué pasa al pedir el domingo, el día 7? Elige una opción: devuelve lo vendido el domingo · devuelve 0 · no compila · el programa se detiene.

- [ ] Escribe ese cuerpo y corre `cargo test task3`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja un cuerpo que devuelva el día correcto, del 1 al 7.

**Validado por:** `task3_sales_of_one_day`

### Tarea 4 · El mejor día
`best_day` devuelve el mejor día como una tupla `(número del día, ventas)`, con el día contado desde 1. Si dos días empatan, gana **el primero**.

🔮 **Predict first:** si comparas cada día con el mejor hasta ahora usando `>=` en vez de `>`, ¿qué día gana un empate entre el martes y el viernes? Anota tu respuesta.

- [ ] Empieza con el lunes como mejor día: `let (mut best_index, mut best_amount) = (0, sales[0]);`.
- [ ] Recorre las posiciones con `for i in 1..sales.len()`. Cuando `sales[i]` sea `>=` que el mejor, guarda `i` y `sales[i]`.
- [ ] Devuelve el número del día, contado desde 1, y sus ventas. Corre `cargo test task4` y compara con tu predicción.
- [ ] Deja una comparación que respete la regla del empate.

**Validado por:** `task4_best_day_of_the_week`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `(a, b)` y `(T1, T2)` | Una tupla y su tipo |
| `tupla.0` | La primera parte de una tupla |
| `let (x, y) = tupla;` | Separa una tupla en dos variables |
| `[a, b, c]` y `[T; n]` | Un arreglo y su tipo: `n` elementos de tipo `T` |
| `[valor; n]` | Un arreglo de `n` copias de `valor` |
| `arreglo[i]` | El elemento en la posición `i`, un `usize` que empieza en 0 |
| `arreglo.len()` | Cuántos elementos tiene, como `usize` |

## 💼 En proyectos reales
- `cargo clippy` marca la tarea 4 con `the loop variable i is used to index sales`: prefiere recorrer el arreglo con iteradores, que dan la posición y el valor a la vez, sin índices. Son del lab 4.5; aquí el índice es el tema.
- Para leer una posición que puede no existir, un equipo usa `.get(i)`, que obliga a tratar el caso de «no hay nada». Necesita `Option`, del lab 3.5.
- Los números que vienen de una persona (el día 1 al 7) y los índices (0 al 6) se convierten en **un solo lugar**, como `sales_on_day`. Repartir los `- 1` por todo el código es la receta de los errores por uno (*off-by-one*).

## 🆘 Pistas
<details><summary>Tarea 3</summary>

1. ¿Qué índice tiene el lunes? ¿Y el domingo?
2. El día que da la persona y el índice del arreglo se diferencian siempre en 1.
</details>

<details><summary>Tarea 4</summary>

1. Con un empate, el día que llega después, ¿tiene que reemplazar al mejor o no?
2. Solo un día que vende **más** reemplaza al mejor.
</details>

## 🎤 Autoevaluación
1. ¿Cuándo devolverías una tupla y cuándo dos funciones separadas? Piensa en `split_soles`.
2. En Python, `lista[-1]` es el último elemento. ¿Por qué en Rust un índice no puede ser negativo?
3. Tu función recibe un `[u32; 7]`. ¿Qué pasa si alguien intenta pasarle las ventas de un mes de 30 días, y por qué es una ventaja?
4. ¿Qué devuelve `sales_on_day(WEEK, 0)` en tu solución? ¿Es un error del que llama o de la función?
5. ¿Por qué un `for` sobre un arreglo (`for t in temps`) es más seguro que un `for` sobre sus índices?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** `(cents / 100, cents % 100)`. Si cambias el orden de las partes, la prueba lo detecta: `left: (50, 12), right: (12, 50)`. Una tupla no tiene nombres, solo posiciones, así que el orden es parte del contrato de la función.

**Tarea 2.**

```rust
let mut total = 0;
for amount in sales {
    total += amount;
}
total
```

**Tarea 3.** El programa se detiene:

```text
thread 'task3_sales_of_one_day' (…) panicked at src\lib.rs:22:5:
index out of bounds: the len is 7 but the index is 7
```

El arreglo tiene 7 elementos, con índices del 0 al 6, y el día 7 pide la posición 7, que no existe. Rust revisa cada índice al correr el programa, y ante una posición fuera de rango se detiene con un *panic* antes que leer memoria que no es del arreglo. En C ese mismo error puede leer lo que haya en la memoria de al lado, sin avisar; Python lanza `IndexError` y JavaScript devuelve `undefined`. La versión correcta es `sales[day - 1]`.

Si el índice es una constante, ni siquiera compila: `sales[7]` da `error: this operation will panic at runtime` con `index out of bounds: the length is 7 but the index is 7`. El compilador solo puede avisar cuando conoce el índice; con `day`, que llega al correr, la revisión ocurre en ese momento.

**Tarea 4.** Con `>=` gana el viernes:

```text
assertion `left == right` failed
  left: (5, 800)
 right: (2, 800)
```

Con `>=`, un día que empata reemplaza al mejor, y el último de los empatados se queda con el puesto. Con `>`, solo un día que vende más lo reemplaza, y el primero se queda.

```rust
let (mut best_index, mut best_amount) = (0, sales[0]);
for i in 1..sales.len() {
    if sales[i] > best_amount {
        best_index = i;
        best_amount = sales[i];
    }
}
(best_index + 1, best_amount)
```

Las pruebas revisan también un mejor día al inicio y otro al final de la semana. Si el rango termina antes, como `1..sales.len() - 1`, el domingo nunca se compara: `left: (6, 600), right: (7, 900)`.

**Autoevaluación.**
1. Una tupla cuando las partes nacen del mismo cálculo y se usan juntas (soles y céntimos salen de la misma división). Dos funciones cuando cada parte tiene sentido por su cuenta.
2. Porque un índice es un `usize`, un entero sin signo: un `-1` ni siquiera es un valor posible de ese tipo. Para el último elemento se usa `arreglo[arreglo.len() - 1]`.
3. No compila: `[u32; 30]` es otro tipo que `[u32; 7]`. El error aparece antes de correr el programa, y no en la ejecución con datos raros. Las funciones que aceptan listas de cualquier largo usan *slices*, del lab 2.5.
4. El programa se detiene con `attempt to subtract with overflow`: `0 - 1` no cabe en un `usize`. La función promete días del 1 al 7, así que el error es de quien llama; en el bloque 3 aprenderás a devolver «no hay día 0» en vez de detenerse.
5. Porque recorre exactamente los elementos que hay: no hay un índice que pueda pasarse del final ni quedarse corto.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
