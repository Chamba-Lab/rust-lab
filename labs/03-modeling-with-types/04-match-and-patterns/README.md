# 🧩 3.4 · `match` y patrones

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Escribir patrones con `|`, `_`, valores y rangos, dentro de variantes y de tuplas.
- Agregar una condición a una rama con una guarda (*guard*) y saber por qué no cuenta para la exhaustividad.
- Usar `if let` cuando solo importa una variante, y `matches!` cuando la respuesta es `true` o `false`.
- Leer un `E0004` y decidir entre tratar un caso o taparlo con `_`.

## 💡 Por qué importa
En el 3.3 escribiste una rama por variante, aunque varias dieran lo mismo. Las reglas reales son más finas: «urgente si es una caída **o** un bug de severidad 5», «crítico si la caída lleva **una hora o más**». Los patrones de Rust expresan esas reglas en la forma del dato, y el compilador revisa que no quede ningún caso sin tratar. Un `switch` de JavaScript o un `if`/`elif` de Python no revisan nada: si falta un caso, el programa sigue de largo.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/04-match-and-patterns/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Patrones más ricos
Un patrón puede ser mucho más que el nombre de una variante:

```rust
pub fn describe(day: u32) -> &'static str {
    match day {
        6 | 7 => "fin de semana",
        1..=5 => "día de semana",
        _ => "no es un día",
    }
}
```

| Patrón | Coincide con |
|---|---|
| `6` | Exactamente ese valor |
| `6 \| 7` | Cualquiera de los dos (también variantes: `A \| B`) |
| `1..=5` | Un valor del rango, los dos extremos incluidos |
| `_` | Cualquier cosa, sin guardarla |
| `T::B { x: 5, .. }` | La variante `B` cuyo campo `x` vale 5, sin mirar el resto |

Los patrones se anidan: dentro de una variante va otro patrón para cada campo. El tipo de retorno `&'static str` quiere decir «un texto entre comillas, guardado dentro del programa»; el lab 5.3 explica el `'static`.

### Tuplas y guardas
Para decidir con dos valores a la vez, se hace `match` sobre una tupla. Una **guarda** (`if` después del patrón) agrega una condición que el patrón no puede expresar:

```rust
pub fn shipping(weight: u32, express: bool) -> u32 {
    match (weight, express) {
        (0, _) => 0,
        (w, true) if w > 1000 => 30,
        (_, true) => 20,
        (_, false) => 10,
    }
}
```

Las ramas se prueban **en orden**, y gana la primera que coincide. Un nombre como `w` en un patrón coincide con cualquier valor y lo guarda.

Cuando el `match` es sobre una referencia, como un `&Ticket`, los nombres del patrón también son referencias: en `Ticket::Outage { minutes }`, `minutes` es un `&u32`. Para compararlo en una guarda, se sigue con `*`, como en el 2.3: `*minutes >= 60`.

### Exhaustividad
Un `match` tiene que cubrir todos los valores posibles; si no, `E0004` dice cuál falta. `_` cubre todo lo que quede, también las variantes que se agreguen mañana, y por eso hay que usarlo con cuidado (tarea 2).

### `if let` y `matches!`
Cuando solo te importa una variante, `if let` evita escribir un `match` con un `_ => {}`:

```rust
if let Payment::Card { last_digits } = payment {
    println!("tarjeta {last_digits}");
}
```

Y cuando la respuesta es `true` si el valor coincide con un patrón, la macro `matches!` lo dice en una línea: `matches!(payment, Payment::Cash)`.

## 📚 Documentación
- [The Rust Book, 6.3: Concise Control Flow with if let](https://doc.rust-lang.org/book/ch06-03-if-let.html)
- [The Rust Book, 19.3: Pattern Syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)
- [La macro `matches!`](https://doc.rust-lang.org/std/macro.matches.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es la mesa de ayuda de una empresa de software. Define dos `enum`, ya escritos:

| Tipo | Variantes |
|---|---|
| `Ticket` | `Question`, con el tema; `Bug`, con su severidad (1 a 5) y si se puede reproducir; `Outage` (caída del servicio), con los minutos que lleva; o `Spam` |
| `Priority` | `Low`, `Medium`, `High` o `Critical` |

Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `is_urgent` | Si el ticket despierta a alguien de noche | 1 |
| `priority` | La prioridad de un ticket | 2 |
| `response_hours` | Las horas para dar una primera respuesta | 3 |
| `outage_minutes` | Los minutos de todas las caídas de una lista | 4 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · ¿Es urgente?
Un ticket es urgente si es una caída, dure lo que dure, o un bug de severidad 5.

- [ ] Escribe el cuerpo con un `match` de **dos** ramas: una que junte los dos casos urgentes con `|`, y `_` para el resto.
- [ ] Corre `cargo test task1`.
- [ ] Corre `cargo clippy`, lee su sugerencia y aplícala.

**Validado por:** `task1_urgent_tickets`

### Tarea 2 · La prioridad
| Ticket | Prioridad |
|---|---|
| Caída de 60 minutos o más | `Critical` |
| Otra caída | `High` |
| Bug de severidad 4 o 5 que se puede reproducir | `High` |
| Bug de severidad 4 o 5 que no se puede reproducir | `Medium` |
| Cualquier otro ticket | `Low` |

🔮 **Predict first:** si la única rama de las caídas es `Ticket::Outage { minutes } if *minutes >= 60 => Priority::Critical`, sin otra rama `Outage`, ¿qué pasa? Elige: las caídas cortas dan `Low` · no compila · el programa se detiene con una caída corta.

- [ ] Escribe el cuerpo con una guarda para las caídas y un rango para la severidad. Para la última fila, junta las variantes con `|`, sin usar `_`.
- [ ] Borra la rama `Ticket::Outage { .. } => Priority::High` y corre `cargo test task2`. Compara con tu predicción y devuelve la rama.
- [ ] Corre `cargo test task2`.
- [ ] Agrega temporalmente una variante `Feature,` al final de `Ticket` y corre `cargo build`. ¿Qué funciones se quejan y cuáles no? Después bórrala.

**Validado por:** `task2_priority_of_a_ticket`

### Tarea 3 · Horas para responder
El plan *premium* responde más rápido, salvo en lo crítico, que siempre es en 1 hora:

| Prioridad | *Premium* | Normal |
|---|---|---|
| `Critical` | 1 | 1 |
| `High` | 4 | 8 |
| `Medium` | 24 | 72 |
| `Low` | 72 | 72 |

- [ ] Escribe el cuerpo con un `match` sobre la tupla `(priority, premium)`, en cinco ramas o menos.
- [ ] Corre `cargo test task3`.

**Validado por:** `task3_hours_to_answer`

### Tarea 4 · Minutos caídos
`outage_minutes` suma los minutos de todas las caídas de una lista; los demás tickets no suman nada.

- [ ] Escribe el cuerpo con un `for` y un `if let`.
- [ ] Corre `cargo test task4`.

**Validado por:** `task4_minutes_of_outages`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test` y `cargo clippy`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `A \| B =>` | Una rama para dos patrones |
| `1..=5 =>` | Un rango con los dos extremos |
| `_ =>` | Todo lo demás |
| `T::B { x: 5, .. }` | Un patrón con un valor fijo para un campo |
| `patrón if condición =>` | Una rama con guarda |
| `match (a, b) { (p, q) => … }` | Decide con dos valores a la vez |
| `if let patrón = valor { … }` | Corre el bloque solo si el valor coincide |
| `matches!(valor, patrón)` | `true` si el valor coincide con el patrón |

## 💼 En proyectos reales
- `_ =>` es cómodo, pero el compilador ya no te avisa cuando aparece una variante nueva. En la tarea 2 lo viste: `priority` se quejó por `Feature` y `is_urgent` no. Para `is_urgent` está bien, porque una variante nueva casi nunca es urgente; en `priority`, olvidarla sería un error silencioso. Decide caso por caso.
- Las guardas no cuentan para la exhaustividad: una cadena de guardas casi siempre termina con una rama sin guarda que «atrapa» el resto. Revisa que lo que atrapa sea lo que quieres.
- El orden de las ramas es parte de la lógica: una rama general antes que una específica la vuelve inalcanzable, y el compilador avisa `unreachable pattern`. No ignores ese aviso.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. El patrón `Ticket::Bug { severity: 4..=5, reproducible: true }` describe una fila entera de la tabla.
2. En la guarda, `minutes` es un `&u32`: para compararlo, `*minutes >= 60`.
</details>

<details><summary>Tarea 3</summary>

1. `(Priority::Critical, _) => 1` cubre las dos columnas de la primera fila.
2. Dos casos distintos que dan 72 pueden ir en una sola rama con `|`.
</details>

## 🎤 Autoevaluación
1. ¿Qué diferencia hay entre `_` y un nombre como `w` en un patrón?
2. ¿Por qué una rama con guarda no cuenta para cubrir un caso?
3. En `priority`, ¿qué pasa si pones la rama `Ticket::Outage { .. }` antes que la de la guarda?
4. ¿Cuándo usarías `if let` en vez de `match`?
5. Te piden agregar `Ticket::Feature`. ¿Por qué es bueno que el código deje de compilar?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11 con Git Bash y Rust 1.100.1.

**Tarea 1.** El `match` de dos ramas pasa la prueba, y Clippy sugiere otra forma:

```text
warning: match expression looks like `matches!` macro
…
help: use `matches!` directly
```

```rust
matches!(
    ticket,
    Ticket::Outage { .. } | Ticket::Bug { severity: 5, .. }
)
```

**Tarea 2.** Sin la rama `Ticket::Outage { .. }`, no compila:

```text
error[E0004]: non-exhaustive patterns: `&Ticket::Outage { .. }` not covered
…
   = note: match arms with guards don't count towards exhaustivity
```

El compilador no evalúa la guarda: no sabe si `*minutes >= 60` puede ser falso, y una caída de 30 minutos no tendría rama.

```rust
match ticket {
    Ticket::Outage { minutes } if *minutes >= 60 => Priority::Critical,
    Ticket::Outage { .. } => Priority::High,
    Ticket::Bug {
        severity: 4..=5,
        reproducible: true,
    } => Priority::High,
    Ticket::Bug {
        severity: 4..=5, ..
    } => Priority::Medium,
    Ticket::Bug { .. } | Ticket::Question { .. } | Ticket::Spam => Priority::Low,
}
```

Sin el `*` en la guarda, `E0308`: `expected &u32, found integer`, la regla del 2.3 para comparaciones. Con `> 60` en vez de `>= 60`, la caída de 60 minutos da `left: High, right: Critical`.

Con la variante `Feature`, solo `priority` deja de compilar (`E0004: &Ticket::Feature not covered`). `is_urgent` compila: su `_` del `matches!` la cubre. `outage_minutes` también, porque `if let` no necesita cubrir nada.

**Tarea 3.**

```rust
match (priority, premium) {
    (Priority::Critical, _) => 1,
    (Priority::High, true) => 4,
    (Priority::High, false) => 8,
    (Priority::Medium, true) => 24,
    (Priority::Medium, false) | (Priority::Low, _) => 72,
}
```

Si te falta un caso, `E0004` dice cuál con la tupla entera, por ejemplo `` `(&Priority::Low, _)` not covered ``.

**Tarea 4.**

```rust
let mut total = 0;
for ticket in tickets {
    if let Ticket::Outage { minutes } = ticket {
        total += minutes;
    }
}
total
```

`minutes` es un `&u32`, y la suma lo acepta sin `*` (2.3).

**Autoevaluación.**
1. Los dos coinciden con cualquier valor, pero `_` no lo guarda, y un nombre sí: puedes usarlo en la guarda o en la rama.
2. Porque el compilador no sabe si la condición se cumplirá; solo mira los patrones.
3. Esa rama atrapa todas las caídas, y la de la guarda nunca se alcanza: el compilador avisa `unreachable pattern`, y la caída de 60 minutos da `High` en vez de `Critical`.
4. Cuando solo una variante te interesa y las demás no hacen nada.
5. Porque el compilador te lleva a cada `match` que tiene que decidir qué hacer con el caso nuevo, en vez de que un `_` lo trate sin que nadie lo piense.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
