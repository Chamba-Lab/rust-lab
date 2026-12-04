# 🧩 1.4 · Control de flujo

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Tomar decisiones con `if` y `else if`, y usar `if` como una expresión que produce un valor.
- Repetir un paso un número fijo de veces con `for` sobre un rango.
- Repetir mientras se cumpla una condición, con `while`.
- Buscar un valor con `loop` y devolverlo con `break`.

## 💡 Por qué importa
En el 1.2 calculaste un depósito a tres años escribiendo la misma línea tres veces. Con 30 años no sirve. Los bucles de Rust se parecen a los de Python, pero hay dos diferencias que confunden al principio: `if` también produce un valor, como el operador ternario de JavaScript, y los rangos tienen sus propias reglas sobre dónde terminan.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/01-first-steps/04-control-flow/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### `if` como expresión (*if expression*)
Un `if` elige entre caminos según una condición, y la condición tiene que ser un `bool`. A diferencia de Python, Rust no trata un número o un texto como verdadero o falso: `if count {` con un entero no compila (`expected bool, found integer`). Se compara de forma explícita:

| Rust | Python |
|---|---|
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Los mismos |
| `a && b`, `a \|\| b`, `!a` | `a and b`, `a or b`, `not a` |

Como en el 1.3 viste que un bloque vale su última expresión, un `if` también puede producir un valor: cada rama es un bloque, y el `if` vale lo que vale la rama que se ejecutó. Es el `condición ? a : b` de JavaScript:

```rust
let is_member = true;
let fee = if is_member { 0 } else { 500 };
```

Para más de dos caminos se encadena `else if`, y las condiciones se revisan en orden, de arriba hacia abajo.

### `for` y los rangos (*ranges*)
`for` recorre una secuencia, como en Python. La más simple es un **rango** de enteros, que se escribe `inicio..fin` o `inicio..=fin`:

```rust
let mut total = 0;
for n in 1..4 {
    total += n;
}
```

`total += n` es una forma corta de `total = total + n`; también existen `-=`, `*=` y `/=`. Cuando el cuerpo no usa el número de la vuelta, se nombra `_`: `for _ in 0..years { … }`.

### Repetir mientras se cumpla una condición: `while`
Cuando no sabes cuántas vueltas hacen falta, solo cuándo parar, usas `while`. El cuerpo se repite mientras la condición sea verdadera:

```rust
let mut balance = 100;
let mut months = 0;
while balance < 150 {
    balance += 20;
    months += 1;
}
// months vale 3: 120, 140 y 160
```

Algo dentro del cuerpo tiene que acercar la condición a ser falsa, o el bucle no termina nunca.

### `loop` y `break` con valor
`loop` repite sin condición, hasta que un `break` lo corta. Además, `loop` es una expresión: `break valor` termina el bucle y hace que el `loop` valga `valor`. Sirve para buscar el primer número que cumple algo:

```rust
let mut n = 1;
let first = loop {
    if n * n > 50 {
        break n;
    }
    n += 1;
};
// first vale 8: el primer número cuyo cuadrado pasa de 50
```

### Etiquetas de bucle (*loop labels*)
Con un bucle dentro de otro, `break` corta solo el de adentro. Para cortar los dos, le pones una **etiqueta** al de afuera, un nombre que empieza con apóstrofo, y se la das a `break`:

```rust
let mut found = 0;
'rows: for row in 1..10 {
    for seat in 1..10 {
        if row * seat == 12 {
            found = row * 100 + seat;
            break 'rows;
        }
    }
}
// found vale 206: fila 2, asiento 6
```

## 📚 Documentación
- [The Rust Book, 3.5: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [The Rust Reference: Loops and other breakable expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
- [The Rust Reference: Range expressions](https://doc.rust-lang.org/reference/expressions/range-expr.html)
- [Índice de errores: E0317](https://doc.rust-lang.org/error_codes/E0317.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) calcula las cuentas de una cuenta de ahorros. Los saldos y las comisiones van en céntimos, con enteros; los intereses, con `f64`, como en el 1.2. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `monthly_fee` | La comisión mensual según el saldo | 1 |
| `balance_after_years` | El saldo de un depósito después de varios años | 2 |
| `years_to_reach` | Cuántos años tarda un depósito en llegar a una meta | 3 |
| `monthly_deposit_needed` | El depósito mensual más chico que llega a una meta | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · La comisión mensual
El banco cobra una comisión de mantenimiento según el saldo: con menos de 1000 soles (100 000 céntimos) cobra 10 soles; con menos de 5000 soles, 5 soles; desde 5000 soles, nada. En Rust, un `_` dentro de un número solo ayuda a leerlo: `100_000` es cien mil.

🔮 **Predict first:** si escribes el cuerpo de `monthly_fee` con dos ramas y sin `else` final, `if balance < 100_000 { 1000 } else if balance < 500_000 { 500 }`, ¿qué pasa? Elige una opción: un saldo de 5000 soles da 0 · no compila · el programa se detiene con un saldo de 5000 soles.

- [ ] Escribe ese cuerpo y corre `cargo test task1`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja en `monthly_fee` un cuerpo que cubra los tres casos.

**Validado por:** `task1_monthly_fee_by_balance`

### Tarea 2 · Un depósito a varios años
Es la tarea 3 del 1.2, ahora con cualquier número de años: cada año el saldo se multiplica por `1.0 + yearly_rate`. Con 0 años, el saldo es el depósito.

🔮 **Predict first:** si el bucle es `for _ in 1..years`, ¿cuántas veces corre el cuerpo con `years = 3`? Anota el número.

- [ ] En `balance_after_years`, declara `let mut balance = deposit;`, actualízalo dentro de `for _ in 1..years` y devuelve `balance`.
- [ ] Corre `cargo test task2` y compara lo que muestra con tu predicción.
- [ ] Deja un rango que haga una vuelta por año.

**Validado por:** `task2_balance_after_some_years`

### Tarea 3 · Cuántos años hasta la meta
`years_to_reach` cuenta cuántos años completos necesita un depósito para llegar a `goal` o pasarla. Si el depósito ya llega, son 0 años. 1000 soles al 10 % pasan de 1300 al tercer año (1331).

- [ ] Usa un `while`: mientras el saldo no llegue a la meta, suma un año de interés y cuenta el año.
- [ ] Corre `cargo test task3`.

**Validado por:** `task3_years_to_reach_a_goal`

### Tarea 4 · El depósito mensual que alcanza
Quieres juntar `goal` soles en `months` meses depositando lo mismo cada mes, en soles enteros. Al final de cada mes el saldo gana el interés del mes (`monthly_rate`) y luego se suma el depósito. `monthly_deposit_needed` devuelve el depósito **más chico** que llega a la meta: para 1200 soles en 12 meses sin interés, 100.

- [ ] Con un `loop`, prueba depósitos de 1 en 1 desde 1. Para cada uno, calcula con un `for` el saldo después de `months` meses.
- [ ] Corta el `loop` con `break` y el primer depósito que llega a la meta, y haz que la función devuelva lo que vale el `loop`.
- [ ] Corre `cargo test`: las cuatro pruebas en verde.

**Validado por:** `task4_smallest_monthly_deposit`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `if c { a } else if d { b } else { e }` | Elige una rama; como expresión, vale lo que vale la rama elegida |
| `for x in rango { … }` | Repite el cuerpo una vez por cada valor del rango |
| `while c { … }` | Repite el cuerpo mientras `c` sea `true` |
| `loop { … }` | Repite el cuerpo hasta un `break` |
| `break valor` | Termina un `loop` y le da `valor` como resultado |
| `'nombre: for …` y `break 'nombre` | Termina el bucle con esa etiqueta, aunque estés en uno de adentro |
| `x += 1` | Lo mismo que `x = x + 1` |

## 💼 En proyectos reales
- Los saltos de una tarifa (`< 100_000`, `< 500_000`) son donde más errores aparecen. Por eso las pruebas de la tarea 1 revisan justo los bordes, 99 999 y 100 000, y no solo un valor del medio. Un equipo prueba los bordes de cada condición.
- La búsqueda de la tarea 4 prueba depósitos de uno en uno. Para montos chicos basta; para montos grandes, un equipo usaría la fórmula financiera directa o una búsqueda que descarte la mitad de los candidatos en cada paso.
- Un `while` o un `loop` que depende de datos de afuera, como un saldo o una tasa, necesita que esos datos garanticen el final: con una tasa de 0 %, `years_to_reach` nunca llegaría a la meta. Por eso su comentario pide tasas mayores que cero, y en el bloque 4 aprenderás a devolver un error en vez de confiar en quien llama.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. ¿Qué valores recorre `0..3`? ¿Y `0..=3`?
2. Para que el cuerpo corra `years` veces, el rango empieza en 0 y no incluye `years`.
</details>

<details><summary>Tarea 3</summary>

1. Necesitas dos variables `mut`: el saldo y los años.
2. Si la prueba tarda unos segundos y falla con `attempt to add with overflow`, el cuerpo del `while` cuenta los años pero no cambia el saldo: el contador siguió hasta desbordar el `u32`.
</details>

<details><summary>Tarea 4</summary>

1. Dentro del `loop` va un `for`, y el saldo empieza en `0.0` en cada intento.
2. El depósito es un `u32`; para sumarlo al saldo, conviértelo con `deposit as f64`.
3. El `loop` puede ser la última expresión de la función: el valor de `break` es lo que la función devuelve.
</details>

## 🎤 Autoevaluación
1. ¿Por qué un `if` que se usa como valor necesita un `else`, y un `if` que solo ejecuta algo no?
2. En Python, `if lista:` pregunta si la lista tiene elementos. ¿Qué tienes que escribir en Rust y por qué el lenguaje no lo deduce?
3. ¿Cuándo eliges `for`, cuándo `while` y cuándo `loop`? Da un ejemplo de cada uno.
4. Una tarifa cambia «desde 1000 soles». ¿Qué dos valores pruebas sí o sí, y por qué?
5. ¿Qué ventaja tiene que `loop` devuelva un valor con `break`, frente a guardar el resultado en una variable `mut` declarada antes?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** No compila:

```text
error[E0317]: `if` may be missing an `else` clause
  --> src\lib.rs:13:40
   |
13 |     if balance < 100_000 { 1000 } else if balance < 500_000 { 500 }
   |                                        ^^^^^^^^^^^^^^^^^^^^^^^---^^
   |                                        |                      |
   |                                        |                      found here
   |                                        expected `u32`, found `()`
   |
   = note: `if` expressions without `else` evaluate to `()`
   = help: consider adding an `else` block that evaluates to the expected type
```

Como expresión, el `if` tiene que valer algo en todos los casos. Sin `else`, con un saldo de 5000 soles no se ejecuta ninguna rama, y en ese caso el `if` valdría `()`, el tipo unidad del 1.3, que no es un `u32`. El compilador no espera a ver qué saldo llega: revisa que **todos** los caminos den un `u32`. Con un `else { 0 }` final, la prueba pasa.

**Tarea 2.** El cuerpo corre dos veces, no tres:

```text
se esperaba 1100, pero salió 1000
```

`inicio..fin` recorre desde `inicio` hasta **antes** de `fin`, como `range(inicio, fin)` en Python: `1..3` es 1 y 2. Con `years = 1`, `1..1` está vacío y el saldo no crece. `inicio..=fin` sí incluye el final. Una vuelta por año es `0..years` (o `1..=years`).

**Tarea 3.**

```rust
let mut balance = deposit;
let mut years = 0;
while balance < goal {
    balance *= 1.0 + yearly_rate;
    years += 1;
}
years
```

La condición es `<` y no `<=`: con 1000 al 50 %, la meta de 1500 se alcanza justo al primer año. Con `<=` la prueba muestra `left: 2, right: 1`.

**Tarea 4.**

```rust
let mut deposit = 1;
loop {
    let mut balance = 0.0;
    for _ in 0..months {
        balance = balance * (1.0 + monthly_rate) + deposit as f64;
    }
    if balance >= goal {
        break deposit;
    }
    deposit += 1;
}
```

El orden importa: si sumas el depósito antes del interés, el primer depósito ya gana interés en su mes, y con un solo mes al 2 % la prueba da `left: 491, right: 500`.

**Autoevaluación.**
1. Porque una expresión tiene que valer algo en todos los casos: sin `else`, un camino dejaría el valor en `()`. Un `if` que solo ejecuta algo vale `()` en todas sus ramas, y eso no choca con nada.
2. Una comparación explícita que dé un `bool`, como `count > 0`. Rust no convierte números ni textos en verdadero o falso, para que la condición diga exactamente lo que se pregunta.
3. `for` cuando sabes cuántas vueltas (los años de un depósito); `while` cuando sabes cuándo parar pero no cuántas vueltas (hasta llegar a una meta); `loop` cuando buscas un valor y lo devuelves al encontrarlo (el primer depósito que alcanza).
4. 999,99 y 1000: el último valor de un tramo y el primero del siguiente. Es donde un `<` cambiado por `<=` se nota.
5. El valor nace en el momento en que se encuentra, sin una variable `mut` que empieza con un valor falso y que alguien podría leer antes de tiempo.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
