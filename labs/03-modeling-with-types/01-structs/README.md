# 🧩 3.1 · Structs

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Agrupar datos relacionados en un tipo propio con campos con nombre (*struct*).
- Crear instancias, leer sus campos y construir una a partir de otra.
- Usar un *struct* de tupla cuando los campos no necesitan nombre.
- Mostrar y comparar tus tipos con `#[derive(Debug, PartialEq)]`.

## 💡 Por qué importa
En el 1.P, una nota final dependía de cuatro números en una tupla, y en el 1.5 una tupla devolvía «el día y la venta» sin decir cuál era cuál. Con dos valores se tolera; con cinco, `envio.3` no le dice nada a quien lee el código, y nada impide confundir el peso con el precio. Un *struct* les pone nombre a los datos y los vuelve un tipo: el compilador sabe qué es un envío, y tú también.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/01-structs/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Un tipo con campos con nombre
Un **struct** (estructura) agrupa varios valores, cada uno con nombre y tipo. Se parece a una `@dataclass` de Python o a un objeto de JavaScript, pero sus campos son fijos: no se agregan ni se quitan al correr.

```rust
struct Student {
    name: String,
    grade: u32,
    passed: bool,
}

let ana = Student { name: String::from("Ana"), grade: 15, passed: true };
println!("{}", ana.name);   // Ana
```

Al crear una **instancia** das todos los campos, en cualquier orden. Un campo se lee con un punto, `ana.grade`, y se cambia si la variable es `mut`: `ana.grade = 16`. El *struct* es dueño de sus campos: cuando `ana` se suelta, se suelta también su `String`.

Si una variable se llama igual que el campo, basta con su nombre (*field init shorthand*):

```rust
let name = String::from("Luis");
let grade = 9;
let luis = Student { name, grade, passed: false };
```

### Construir a partir de otra instancia
Con `..otra` al final, los campos que no escribiste se toman de otra instancia (*struct update syntax*):

```rust
let mut copy = Student { name: String::from("Eva"), ..luis };
copy.grade = 12;
```

### *Structs* de tupla
Cuando los campos no necesitan nombre, porque el tipo ya dice qué son, se usa un *struct* de tupla: `struct Point(i32, i32);`. Se crea como una función, `Point(3, -2)`, y sus campos se leen por posición, `p.0`, como en una tupla. A diferencia de una tupla, `Point` es un tipo propio: no se confunde con otra tupla de dos `i32`.

### Mostrar y comparar: `#[derive]`
Rust no sabe mostrar ni comparar tus tipos hasta que se lo pides. `#[derive(Debug)]` encima del *struct* genera el código para mostrarlo con `{:?}` (o `{:#?}`, un campo por línea), y `#[derive(PartialEq)]` el código para comparar dos instancias con `==`, campo por campo:

```text
Student { name: "Ana", grade: 15, passed: true }
```

```text
Student {
    name: "Eva",
    grade: 12,
    passed: false,
}
```

Qué es exactamente lo que `derive` genera (un *trait*) es tema del bloque 5; por ahora basta saber que se pide así.

### `pub` en los campos
Fuera del módulo donde se define (por ahora, el archivo), un campo sin `pub` no se puede leer. Los *structs* de este lab tienen todos sus campos `pub` para que las pruebas los lean; el lab 3.6 explica cuándo conviene esconderlos.

## 📚 Documentación
- [The Rust Book, 5.1: Defining and Instantiating Structs](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)
- [The Rust Book, 5.2: An Example Program Using Structs](https://doc.rust-lang.org/book/ch05-02-example-structs.html)
- [Rust by Example: Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es el mostrador de envíos de una empresa de mensajería. Define dos tipos, ya escritos:

| Tipo | Qué representa |
|---|---|
| `Parcel` | Un envío: destino (`String`), peso en gramos (`u32`) y si es exprés (`bool`) |
| `BoxSize` | Las medidas de una caja en centímetros: largo, ancho y alto, como *struct* de tupla |

El dinero va en céntimos, como desde el 1.3. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `new_parcel` | Un envío nuevo, no exprés | 1 |
| `shipping_price` | El precio de un envío | 2 |
| `billable_weight` | El peso que se cobra, según el peso real y el tamaño de la caja | 3 |
| `redirect` | El mismo envío, con otro destino | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · Un envío nuevo
`new_parcel` recibe el destino y el peso, y devuelve un `Parcel` que no es exprés.

- [ ] Escribe el cuerpo. El destino llega como `&str` y el campo es un `String`: conviértelo como en el 2.5. Para el peso, usa la forma corta.
- [ ] Corre `cargo test task1`. La prueba también compara lo que muestra `{:?}`.

🔮 **Predict first:** si borras `Debug` de la línea `#[derive(Debug, PartialEq)]` de `Parcel`, ¿qué pasa al correr `cargo test task1`? Elige: la prueba pasa · la prueba falla al comparar · no compila.

- [ ] Haz el cambio y corre `cargo test task1`.
- [ ] Compara lo que muestra con tu predicción, y devuelve el `Debug`.

**Validado por:** `task1_create_a_parcel`

### Tarea 2 · El precio
Un envío cuesta 800 céntimos, más 250 por cada kilo **empezado**: 1000 g es un kilo, pero 1001 g ya son dos. Si es exprés, el total se duplica.

- [ ] Escribe el cuerpo. Para dividir redondeando hacia arriba, los enteros tienen el método `div_ceil`: `1001_u32.div_ceil(1000)` da 2.
- [ ] Corre `cargo test task2`.

**Validado por:** `task2_price_of_a_parcel`

### Tarea 3 · El peso que se cobra
Una caja grande y liviana ocupa espacio en el camión, así que la empresa cobra el mayor entre el peso real y el **peso volumétrico**: un gramo por cada 5 cm³ completos de la caja, es decir, el volumen entre 5 con división entera. Una caja de 40 × 30 × 20 cm pesa, para la empresa, 24000 / 5 = 4800 g, aunque lleve 1500.

- [ ] Escribe el cuerpo leyendo las medidas de `size` por posición.
- [ ] Corre `cargo test task3`.

**Validado por:** `task3_billable_weight_of_a_box`

### Tarea 4 · Cambiar el destino
`redirect` recibe un envío y un destino nuevo, y devuelve el mismo envío con ese destino. Los demás campos no cambian.

- [ ] Escribe el cuerpo con `..parcel` para tomar los campos que no cambian.
- [ ] Corre `cargo test task4`.

🔮 **Predict first:** `..original` toma campos de `original`. ¿Se puede seguir usando `original` después? Agrega temporalmente esta función al final de `lib.rs`, pero antes de correrla elige qué pasa: compila · no compila.

```rust
pub fn partial_move() -> usize {
    let original = new_parcel("Cusco", 500);
    let urgent = Parcel { express: true, ..original };
    original.destination.len()
}
```

- [ ] Corre `cargo test task4` y compara con tu predicción.
- [ ] Cambia la última línea por `original.weight_grams as usize` y corre de nuevo. Después borra la función.

**Validado por:** `task4_redirect_a_parcel`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `struct T { campo: Tipo, … }` | Define un tipo con campos con nombre |
| `T { campo: valor, … }` | Crea una instancia, con todos los campos |
| `T { campo, … }` | Forma corta: el campo toma la variable del mismo nombre |
| `T { campo: valor, ..otra }` | Toma de `otra` los campos que no escribiste |
| `struct T(A, B);` y `t.0` | Un *struct* de tupla y su primer campo |
| `#[derive(Debug, PartialEq)]` | Permite mostrar con `{:?}` y comparar con `==` |
| `{:#?}` | Muestra un valor con un campo por línea |
| `a.div_ceil(b)` | Divide enteros redondeando hacia arriba |

## 💼 En proyectos reales
- Casi todo tipo de un proyecto lleva `#[derive(Debug)]`: sin él no se puede imprimir para depurar, ni usarlo en `assert_eq!`. Muchos equipos lo piden en todo tipo público.
- Un *struct* de tupla con un solo campo, como `struct Grams(u32);`, es un patrón común (*newtype*): el compilador ya no deja pasar gramos donde se esperan céntimos, aunque los dos sean `u32`. Lo usarás en el proyecto del bloque.
- La forma `..otra` se usa sobre todo para configuraciones con muchos campos: se escriben los que cambian y el resto sale de una configuración base.

## 🆘 Pistas
<details><summary>Tarea 1</summary>

1. ¿Qué método del 2.5 convierte un `&str` en un `String`?
2. `Parcel { destination: destination.to_string(), weight_grams, express: false }`.
</details>

<details><summary>Tarea 2</summary>

1. ¿Cuántos kilos empezados tiene `parcel.weight_grams`? Usa `div_ceil(1000)`.
2. Calcula el precio normal en una variable, y devuélvelo duplicado o no con un `if` como expresión.
</details>

<details><summary>Tarea 3</summary>

1. `size.0 * size.1 * size.2` es el volumen en cm³.
2. Divide entre 5 y quédate con el mayor de los dos pesos.
</details>

## 🎤 Autoevaluación
1. ¿Qué te da un *struct* que no te da una tupla con los mismos valores?
2. ¿Cuándo elegirías un *struct* de tupla en vez de uno con campos con nombre?
3. ¿Por qué Rust no muestra tus tipos con `{:?}` hasta que pones `#[derive(Debug)]`?
4. Después de `Parcel { express: true, ..original }`, ¿qué campos de `original` siguen usables y por qué?
5. Una función recibe `parcel: &Parcel`. ¿Puede leer `parcel.weight_grams`? ¿Puede cambiarlo?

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
Parcel {
    destination: destination.to_string(),
    weight_grams,
    express: false,
}
```

Sin `Debug`, no compila: las pruebas usan `{:?}` y `assert_eq!`, que necesitan mostrar el valor si la comparación falla.

```text
error[E0277]: `Parcel` doesn't implement `Debug`
   = help: the trait `Debug` is not implemented for `Parcel`
```

Si escribes `weight` en vez de `weight_grams` en la forma corta, el compilador avisa dos veces: no existe la variable `weight` (`E0425`) y `Parcel` no tiene un campo `weight` (`E0560`).

**Tarea 2.** 1000 g es un kilo (1050), 1001 g son dos (1300), 0 g ninguno (800). Con `/ 1000` en vez de `div_ceil`, 1200 g da un solo kilo y la prueba falla con `left: 1050`.

```rust
let kilos = parcel.weight_grams.div_ceil(1000);
let price = 800 + 250 * kilos;
if parcel.express { price * 2 } else { price }
```

**Tarea 3.**

```rust
let volumetric = size.0 * size.1 * size.2 / 5;
if volumetric > parcel.weight_grams {
    volumetric
} else {
    parcel.weight_grams
}
```

**Tarea 4.**

```rust
Parcel {
    destination: destination.to_string(),
    ..parcel
}
```

`partial_move` no compila:

```text
error[E0382]: borrow of moved value: `original.destination`
   |
   |     let urgent = Parcel { express: true, ..original };
   |                  ------------------------------------ value moved here
   |     original.destination.len()
   |     ^^^^^^^^^^^^^^^^^^^^ value borrowed here after move
   |
   = note: move occurs because `original.destination` has type `String`, which does not implement the `Copy` trait
```

`..original` se lleva cada campo que toma, con las reglas del 2.2: el `String` del destino se mueve a `urgent`, y el peso, un `u32`, se copia. Por eso, con `original.weight_grams as usize` en la última línea, compila: `original` quedó movido **en parte** (*partial move*), y lo que se copió sigue siendo suyo. En `redirect` no pasa nada de esto porque el destino viejo no se toma: lo reemplazas por uno nuevo.

**Autoevaluación.**
1. Nombres para cada valor y un tipo propio: el compilador no deja pasar un `Parcel` donde se espera otra cosa, y el código dice `parcel.weight_grams` en vez de `parcel.1`.
2. Cuando el significado de cada posición es obvio por el tipo, como unas medidas o unas coordenadas, o cuando hay un solo campo y lo que importa es el tipo nuevo (*newtype*).
3. Porque no hay una forma única de mostrar un tipo: Rust no genera código que no pediste. Con `derive` lo pides.
4. Los campos que se copiaron, porque su tipo es `Copy` (números y `bool`). Los que se movieron, como un `String`, ya no.
5. Puede leerlo, porque una referencia `&` permite mirar. No puede cambiarlo: para eso haría falta `&mut Parcel` (lab 2.4).
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
