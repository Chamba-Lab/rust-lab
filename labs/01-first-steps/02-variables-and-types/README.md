# 🧩 1.2 · Variables y tipos

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Declarar variables con `let` y decidir cuándo necesitan `mut`.
- Reutilizar un nombre con *shadowing* para transformar un valor paso a paso.
- Elegir el tipo numérico adecuado (`i32`, `u8`, `u32`, `i64`, `f64`) y convertir entre tipos con `as`.
- Correr las pruebas del curso con `cargo test` y leer un fallo: qué prueba, dónde y qué valores.

## 💡 Por qué importa
En el lab 1.1 viste que el compilador revisa los tipos antes de correr nada. Aquí aprendes a elegirlos. En Python un número es un número; en Rust decides cuánto ocupa, si puede ser negativo y si lleva decimales. Elegir mal no da un error de sintaxis: da un resultado equivocado o un programa que se detiene, justo el tipo de fallo que se pregunta en las entrevistas.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/01-first-steps/02-variables-and-types/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Variables inmutables por defecto (*immutable*)
En Python cualquier variable puede cambiar en cualquier momento, y en un programa largo cuesta saber quién la cambió. Rust lo da vuelta: una variable declarada con `let` es **inmutable**, no se puede reasignar.

```rust
let year = 2026;
year = 2027; // error[E0384]: cannot assign twice to immutable variable `year`
```

Quien lee `let year = 2026;` sabe que `year` vale 2026 hasta el final, sin buscar más abajo.

### Variables que cambian: `mut`
Cuando un valor sí tiene que cambiar, como un contador o un saldo, lo dices al declararlo con `mut` (de *mutable*):

```rust
let mut steps = 0;
steps = steps + 1;
steps = steps + 1; // steps vale 2
```

`mut` es una señal para quien lee: aquí hay algo que cambia, préstale atención.

### Volver a declarar un nombre (*shadowing*)
A veces un valor pasa por varios pasos y no quieres inventar `price2` y `price3`. Rust te deja declarar otra vez el mismo nombre con `let`. La nueva variable **tapa** (*shadows*) a la anterior, y puede tener otro tipo:

```rust
let price = 100;           // un entero
let price = price * 2;     // 200, otra variable con el mismo nombre
let price = price as f64;  // 200.0, ahora con decimales
```

No es lo mismo que `mut`: cada `let` crea una variable nueva, y ninguna cambia.

### Tipos numéricos
Rust tiene varios tipos de número. Cada uno dice cuánto ocupa en memoria y qué valores admite:

| Tipo | Qué guarda | Rango |
|---|---|---|
| `u8` | Enteros sin signo (*unsigned*) de 8 bits | 0 a 255 |
| `u32` | Enteros sin signo de 32 bits | 0 a unos 4 mil millones |
| `i32` | Enteros con signo de 32 bits; el tipo por defecto de un entero | unos ±2 mil millones |
| `i64` | Enteros con signo de 64 bits | unos ±9 trillones |
| `f64` | Números con decimales (*floating point*); el tipo por defecto de un decimal | muy amplio, con unos 15 dígitos de precisión |

Rust deduce el tipo cuando puede (*type inference*): `let n = 5;` es un `i32` y `let x = 5.0;` es un `f64`. Para elegir otro, lo escribes después de `:`, como en `let age: u8 = 30;`. Fíjate en el punto: `5` es un entero y `5.0` es un decimal. Rust nunca mezcla tipos en una operación por su cuenta. `5.0 / 2` no compila: los dos lados tienen que ser del mismo tipo.

Además de enteros y decimales, Rust tiene `bool` (`true` o `false`) y `char` (una letra, como `'ñ'`). En este lab no los usas.

### Convertir entre tipos: `as`
Como Rust no mezcla tipos, la conversión la pides tú, con `as`:

```rust
let small: u8 = 200;
let big = small as u32;   // 200, ahora como u32
let ratio = big as f64;   // 200.0
```

Los `f64` traen operaciones de redondeo que se llaman con un punto: `x.round()` (al entero más cercano), `x.floor()` (hacia abajo) y `x.ceil()` (hacia arriba). Devuelven otro `f64`. Por ejemplo, `(4.2_f64).ceil()` vale `5.0`.

## 📚 Documentación
- [The Rust Book, 3.1: Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [The Rust Book, 3.2: Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [The Rust Reference: Type cast expressions (`as`)](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions)
- [Métodos de `f64`: `round`, `floor`, `ceil`](https://doc.rust-lang.org/std/primitive.f64.html#method.round)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) tiene cuatro funciones, una por tarea, y cada una trae su cuerpo como `todo!()`: una marca de «falta escribir esto» que detiene el programa si se ejecuta. Las firmas ya vienen escritas. Por ejemplo:

```rust
pub fn average(a: i32, b: i32, c: i32) -> f64 {
    todo!()
}
```

Se leen así: la función `average` recibe tres `i32` y devuelve un `f64`. `pub` la hace visible para las pruebas. El lab 1.3 explica las funciones a fondo; por ahora basta con una regla: **la última línea del cuerpo, sin `;` al final, es lo que la función devuelve**. Una función completa, en otro caso:

```rust
pub fn seconds_in_days(days: u32) -> u32 {
    let hours = days * 24;
    let minutes = hours * 60;
    minutes * 60
}
```

La línea `#![allow(unused_variables)]` del inicio apaga los avisos que da el compilador mientras los parámetros no se usan. Bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Para correrlas todas:

PowerShell o Bash:

```bash
cargo test
```

Al principio fallan las cuatro con `not yet implemented`: es el `todo!()`. Cada fallo se lee así:

```text
---- task1_average_of_three_grades stdout ----

thread 'task1_average_of_three_grades' (…) panicked at src\lib.rs:12:5:
not yet implemented
```

La primera línea nombra la prueba. *Panicked at* (se detuvo en) da el archivo, la línea y la columna donde falló, y debajo va el motivo. Cuando una prueba compara dos valores, el motivo muestra `left` (lo que devolvió tu función) y `right` (lo esperado). Para correr solo las pruebas de una tarea, agrega su nombre o una parte: `cargo test task1`.

## ✅ Tareas

### Tarea 1 · El promedio de tres notas
La función `average` recibe tres notas enteras y devuelve su promedio **con decimales**: el de 7, 8 y 8 es 7,666…

🔮 **Predict first:** ¿qué devuelve `((7 + 8 + 8) / 3) as f64`? Anota el número.

- [ ] Escribe como cuerpo de `average` la línea `((a + b + c) / 3) as f64`.
- [ ] Corre `cargo test task1` y compara lo que muestra con tu predicción.
- [ ] Deja en `average` un cuerpo que devuelva el promedio con sus decimales.

**Validado por:** `task1_average_of_three_grades`

### Tarea 2 · El peso de un envío
Un envío tiene hasta 255 cajas de hasta 255 gramos cada una, así que los parámetros son `u8`. La función `total_weight_grams` devuelve el peso total como `u32`.

🔮 **Predict first:** con 20 cajas de 200 gramos, ¿qué pasa con `(boxes * grams_per_box) as u32`? Elige una opción: devuelve 4000 · devuelve otro número · no compila · el programa se detiene.

- [ ] Escribe esa línea como cuerpo de `total_weight_grams`.
- [ ] Corre `cargo test task2` y compara lo que muestra con tu predicción.
- [ ] Deja en la función un cuerpo que dé el peso correcto para cualquier envío de hasta 255 cajas de 255 gramos.

**Validado por:** `task2_total_weight_of_a_shipment`

### Tarea 3 · Un depósito a tres años
Un depósito gana `yearly_rate` al año (0.10 es 10 %), y lo ganado se suma al saldo cada año. Por ejemplo, 1000 al 10 % quedan en 1100, luego 1210 y luego 1331.

- [ ] En `balance_after_three_years`, declara una variable `balance` que empiece en `deposit`.
- [ ] Actualízala tres veces, una por año, multiplicándola por `1.0 + yearly_rate`.
- [ ] Devuelve `balance`.

**Validado por:** `task3_balance_after_three_years`

### Tarea 4 · Redondear a soles enteros
`to_whole_soles` recibe un monto con céntimos y lo devuelve en soles enteros, **redondeado al más cercano**: 2,99 es 3 y 12,49 es 12.

🔮 **Predict first:** ¿qué devuelve `2.99 as i64`? Elige: 2 · 3 · no compila.

- [ ] Escribe `amount as i64` como cuerpo de `to_whole_soles`.
- [ ] Corre `cargo test task4` y compara lo que muestra con tu predicción.
- [ ] Deja en la función un cuerpo que redondee al sol más cercano.

**Validado por:** `task4_amount_rounded_to_whole_soles`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Comando o sintaxis | Qué hace |
|---|---|
| `cargo test` | Compila el paquete con sus pruebas y corre todas |
| `cargo test task2` | Corre solo las pruebas cuyo nombre contiene `task2` |
| `todo!()` | Marca código sin escribir; si se ejecuta, detiene el programa con `not yet implemented` |
| `valor as Tipo` | Convierte `valor` al tipo `Tipo` |
| `#![allow(unused_variables)]` | Apaga en todo el archivo el aviso de variables sin usar |

## 💼 En proyectos reales
- `cargo test --release` corre las pruebas con optimizaciones, y ahí el desborde de la tarea 2 se comporta distinto (ver ✔️). Por eso los equipos no confían en el modo `release` para detectar estos errores, y en código donde importa usan operaciones explícitas como `checked_mul`, que el bloque 3 enseña.
- Para agrandar un entero sin riesgo, muchos equipos prefieren `u32::from(boxes)` a `boxes as u32`: `from` solo existe cuando la conversión no pierde nada, y el compilador lo garantiza. `as` convierte siempre, pierda o no.
- El dinero real casi nunca se guarda en `f64`: se guarda en céntimos con un entero, o con una biblioteca de decimales, para no acumular errores de redondeo.

## 🆘 Pistas
<details><summary>Tarea 1</summary>

1. ¿En qué momento se convierten los enteros a `f64`: antes o después de dividir?
2. Convierte la suma a `f64` primero (el *shadowing* te sirve), y divide entre `3.0`.
</details>

<details><summary>Tarea 2</summary>

1. ¿De qué tipo es el resultado de multiplicar dos `u8`? ¿Cabe 4000 en ese tipo?
2. Convierte cada parámetro a `u32` antes de multiplicar.
</details>

<details><summary>Tarea 4</summary>

1. Revisa en Conceptos qué operaciones de redondeo tiene un `f64`.
2. Redondea primero y convierte después.
</details>

## 🎤 Autoevaluación
1. Un compañero llena una función de `let mut` «por si acaso». ¿Qué pierde quien lee ese código?
2. ¿En qué se diferencia `let x = x + 1;` de `x = x + 1;`? ¿Qué necesita cada uno para compilar?
3. Tienes que guardar la edad de una persona y el número de habitantes de un país. ¿Qué tipo eliges para cada uno, y por qué no `u8` para los dos?
4. ¿Por qué `((a + b + c) / 3) as f64` no da el promedio con decimales, aunque devuelva un `f64`?
5. Tu programa pasó todas las pruebas con `cargo test --release`. ¿Por qué eso no garantiza que no haya desbordes?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** Devuelve `7`, no 7,666:

```text
se esperaba 7.666666666666667, pero salió 7
```

`(7 + 8 + 8) / 3` es una división entre enteros: 23 entre 3 da 7 y se descarta el resto. El `as f64` llega tarde y convierte un 7 ya cortado. Para conservar los decimales, convierte antes de dividir:

```rust
let sum = a + b + c;
let sum = sum as f64;
sum / 3.0
```

**Tarea 2.** El programa se detiene:

```text
thread 'task2_total_weight_of_a_shipment' (…) panicked at src\lib.rs:…:
attempt to multiply with overflow
```

*Attempt to multiply with overflow* quiere decir que el resultado no cabe en el tipo. Multiplicar dos `u8` da otro `u8`, y 4000 no cabe en 0 a 255. Igual que en la tarea 1, el `as u32` llega tarde. En modo `dev`, Rust revisa cada operación y detiene el programa con un **panic** (*panic*: el programa se detiene a propósito porque algo salió mal) antes que seguir con un número falso. Convierte antes de multiplicar: `boxes as u32 * grams_per_box as u32`.

Con `cargo test --release` esa revisión no se hace, y el mismo código devuelve otro número sin avisar:

```text
assertion `left == right` failed
  left: 160
 right: 4000
```

En `release` el número «da la vuelta» (*wraps around*): 4000 − 15 × 256 = 160.

**Tarea 3.** Sin `mut`, la primera reasignación no compila: `error[E0384]: cannot assign twice to immutable variable `balance``. Con `let mut balance = deposit;` y tres líneas `balance = balance * (1.0 + yearly_rate);`, la prueba pasa. También vale `deposit * (1.0 + yearly_rate).powi(3)`, pero la tarea practica `mut`.

**Tarea 4.** Devuelve `2`:

```text
assertion `left == right` failed
  left: 2
 right: 3
```

`as` convierte un decimal a entero **cortando** la parte decimal, no redondeando, así que 2,99 queda en 2. Redondea primero: `amount.round() as i64`.

**Autoevaluación.**
1. La señal: con todo `mut`, quien lee ya no sabe qué valores cambian y tiene que revisar cada línea.
2. `let x = x + 1;` crea una variable nueva (*shadowing*) y compila sin `mut`. `x = x + 1;` cambia la misma variable y solo compila si `x` se declaró con `let mut`.
3. La edad cabe en un `u8` (0 a 255). Los habitantes de un país pasan de 255, y India y China pasan de mil millones: `u32` llega a unos 4 mil millones y sirve hoy, `u64` deja margen. Un `u8` en ese caso desbordaría como en la tarea 2.
4. Porque la división ya ocurrió entre enteros y perdió los decimales antes de convertir: el `as f64` solo convierte el 7.
5. Porque en `release` los desbordes no detienen el programa: el número da la vuelta y las pruebas solo fallan si justo comparan ese caso (la tarea 2 dio 160 en vez de 4000).
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
