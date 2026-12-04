# 🧩 3.5 · Valores que pueden faltar

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Representar un valor que puede no existir con `Option<T>`, sin `null` ni valores inventados.
- Sacar el valor de un `Option` con `match`, `if let`, `let else` y `?`, y saber cuándo `unwrap` es un riesgo.
- Hacer cuentas que pueden desbordarse con `checked_*`, que devuelven `None` en vez de detener el programa.

## 💡 Por qué importa
En el 1.P, «no alcanza ni con 20» se respondía con un 21: una nota que no existe, que quien llama tenía que conocer y revisar. En Python se habría devuelto `None`, y en JavaScript `null`. Los dos tienen el mismo problema: nada obliga a quien llama a revisarlo, y el error aparece lejos, cuando alguien suma `None + 1`. Tony Hoare, que inventó la referencia nula, la llamó «mi error de mil millones de dólares». Rust no tiene `null`: lo que puede faltar lo dice el tipo, y el compilador no deja usarlo sin revisar.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/05-missing-values/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### `Option<T>`: algo o nada
`Option` es un `enum` de la biblioteca estándar, como los del 3.3, con dos variantes: `Some(valor)` y `None`. El `<T>` dice el tipo de lo que va adentro: un `Option<u32>` es «un `u32`, o nada». Sus variantes se usan sin escribir `Option::` delante.

```rust
pub fn first_even(numbers: &[u32]) -> Option<u32> {
    for n in numbers {
        if n % 2 == 0 {
            return Some(*n);
        }
    }
    None
}
```

Un `Option<u32>` **no es** un `u32`: `first_even(…) + 1` no compila. Primero hay que preguntar si hay algo adentro.

### Sacar el valor
Con lo que ya conoces del 3.3 y el 3.4:

```rust
match first_even(numbers) {
    Some(n) => format!("el primer par es {n}"),
    None => String::from("no hay pares"),
}

if let Some(n) = first_even(numbers) {
    println!("{n}");
}
```

Dos formas nuevas sirven para «si no hay valor, salgo de la función»:

```rust
// let else: si el patrón no coincide, corre el else, que tiene que salir.
let Some(n) = first_even(numbers) else {
    return String::from("sin pares");
};

// ?: en una función que devuelve Option, si es None, devuelve None.
let n = first_even(numbers)?;
```

Y dos atajos con valor: `.unwrap_or(0)` da el valor o un valor por defecto, y `.unwrap()` da el valor; qué hace cuando no hay, lo descubres en la tarea 3.

### Cuentas que pueden fallar: `checked_*`
Desde el 1.2 sabes que un `u32` que se pasa de su rango detiene el programa en `dev`. Los enteros tienen versiones de cada operación que devuelven un `Option` en vez de detenerse: `checked_add`, `checked_sub`, `checked_mul` y `checked_div` (que da `None` al dividir entre 0).

```rust
250_u32.checked_add(10)   // Some(260)
5_u32.checked_sub(10)     // None: un u32 no baja de 0
10_u32.checked_div(0)     // None
```

## 📚 Documentación
- [The Rust Book, 6.1: The Option Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values)
- [The Rust Book, 6.3: Staying on the "Happy Path" with let...else](https://doc.rust-lang.org/book/ch06-03-if-let.html)
- [El tipo `Option`](https://doc.rust-lang.org/std/option/enum.Option.html) y [`u32::checked_sub`](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_sub)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es la secretaría de un colegio. Define `Student`, un *struct* con nombre y nota (0 a 20), y una función privada ya escrita, `final_grade`, que calcula la nota final como en el 1.P. El dinero va en céntimos. Hay una función por tarea, con su cuerpo como `todo!()`:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `min_final_exam` | La nota mínima del examen final para aprobar, si existe | 1 |
| `grade_of` | La nota de un alumno, si está en la lista | 2 |
| `report_line` | Una línea del reporte de notas | 3 |
| `fund_after_trip` | Lo que queda en el fondo del salón después de pagar un paseo, si alcanza | 4 |

La línea `#![allow(unused_variables, dead_code)]` apaga los avisos de lo que todavía no se usa; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · El mínimo para aprobar, si existe
`min_final_exam` recibe las tres primeras notas y devuelve la nota más baja del examen final (0 a 20) con la que la nota final llega a 11. Si ni con 20 se llega, devuelve `None`.

🔮 **Predict first:** la firma dice `-> Option<u32>`. ¿Qué pasa si, al encontrar la nota, escribes `return exam;` en vez de `return Some(exam);`? Elige: compila, porque Rust lo envuelve solo · no compila.

- [ ] Escribe el cuerpo: prueba cada nota de 0 a 20 con `final_grade` y devuelve la primera que alcance.
- [ ] Cambia temporalmente `Some(exam)` por `exam`, corre `cargo test task1` y compara con tu predicción. Después devuélvelo.
- [ ] Corre `cargo test task1`.

**Validado por:** `task1_lowest_final_exam_to_pass`

### Tarea 2 · Buscar una nota
`grade_of` devuelve la nota del alumno que se llama exactamente `name`, o `None` si no está.

- [ ] Escribe el cuerpo con un `for` sobre la lista. Un `String` se compara con un `&str` usando `==`.
- [ ] Corre `cargo test task2`.

**Validado por:** `task2_find_a_grade`

### Tarea 3 · Una línea del reporte
| Caso | Línea |
|---|---|
| Nota de 11 o más | `Ana: 15, aprueba` |
| Nota menor que 11 | `Luis: 9, desaprueba` |
| No está en la lista | `Sin notas para Eva` |

🔮 **Predict first:** si sacas la nota con `let grade = grade_of(roster, name).unwrap();`, ¿qué pasa con `"Eva"`? Elige: `grade` vale 0 · no compila · el programa se detiene.

- [ ] Escribe ese cuerpo con `unwrap` y corre `cargo test task3`. Compara con tu predicción.
- [ ] Reemplaza el `unwrap` por un `let else` que devuelva la línea de «Sin notas».
- [ ] Corre `cargo test task3`.

**Validado por:** `task3_line_of_the_report`

### Tarea 4 · El fondo del salón
El salón junta dinero para un paseo. `fund_after_trip` devuelve lo que queda en el fondo después de pagar `price_each` por cada uno de los `students`, o `None` si el fondo no alcanza. Si el costo total ni siquiera cabe en un `u32`, también es `None`.

- [ ] Escribe primero `Some(fund - students * price_each)` y corre `cargo test task4`. Lee por qué se detiene.
- [ ] Reescribe el cuerpo con `checked_mul` y `checked_sub`. Para el resultado de `checked_mul`, usa un `let else` que devuelva `None`.
- [ ] Corre `cargo test task4` y luego `cargo clippy`. Aplica su sugerencia.

**Validado por:** `task4_pay_a_trip_from_the_class_fund`

Al final, borra la línea `#![allow(unused_variables, dead_code)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso del compilador.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `Option<T>` | Un `T`, o nada |
| `Some(v)`, `None` | Las dos variantes de `Option` |
| `let Some(v) = x else { return …; };` | Saca el valor, o sale de la función |
| `x?` | En una función que devuelve `Option`: saca el valor, o devuelve `None` |
| `x.unwrap_or(d)` | El valor, o `d` si es `None` |
| `x.unwrap()` | El valor, o detiene el programa si es `None` |
| `a.checked_sub(b)` | `Some(a - b)`, o `None` si el resultado no cabe en el tipo |

## 💼 En proyectos reales
- `unwrap()` en código de producción es una alarma en las revisiones: cada uno es un lugar donde el programa puede detenerse. Se acepta en pruebas, donde detenerse es fallar, y cuando un comentario explica por qué el `None` es imposible.
- Al terminar la tarea 1, `cargo clippy` avisa `manual implementation of Iterator::find` y sugiere una línea con `find`. Es la forma idiomática, pero usa una *closure*, que llega en el lab 4.5: por ahora, el `for` es correcto.
- `?` funciona igual con `Result`, el tipo de los errores, en el bloque 4: es la forma normal de pasar «no se pudo» hacia arriba.
- El dinero se calcula con `checked_*` o con tipos que no pueden desbordarse: un desborde silencioso en `release` (1.2) es un error que nadie ve hasta que el saldo es absurdo.

## 🆘 Pistas
<details><summary>Tarea 1</summary>

1. `for exam in 0..=20` recorre todas las notas posibles, de menor a mayor.
2. `final_grade([grades[0], grades[1], grades[2], exam])`. Si llega a 11, `return Some(exam)`; después del `for`, `None`.
</details>

<details><summary>Tarea 4</summary>

1. `let Some(cost) = students.checked_mul(price_each) else { return None; };`
2. Lo que queda es `fund.checked_sub(cost)`, que ya es un `Option<u32>`.
</details>

## 🎤 Autoevaluación
1. ¿Qué gana quien llama a `min_final_exam` con un `Option` en vez de un 21?
2. ¿Por qué `first_even(numbers) + 1` no compila?
3. ¿Qué diferencia hay entre `let else` y `?`? ¿Cuándo no puedes usar `?`?
4. ¿Cuándo es aceptable un `unwrap()`?
5. ¿Qué pasa con `fund - cost` si `cost` es mayor que `fund`, en `dev` y en `release`?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11 con Git Bash y Rust 1.100.1.

**Tarea 1.** Sin `Some`, no compila. Rust nunca convierte un valor en `Option` por su cuenta:

```text
error[E0308]: mismatched types
   |                    ^^^^ expected `Option<u32>`, found `u32`
help: try wrapping the expression in `Some`
```

```rust
for exam in 0..=20 {
    if final_grade([grades[0], grades[1], grades[2], exam]) >= 11 {
        return Some(exam);
    }
}
None
```

**Tarea 2.**

```rust
for student in roster {
    if student.name == name {
        return Some(student.grade);
    }
}
None
```

**Tarea 3.** Con `unwrap`, la línea de `"Eva"` detiene el programa:

```text
thread 'task3_line_of_the_report' (…) panicked at src\lib.rs:…:
called `Option::unwrap()` on a `None` value
```

```rust
let Some(grade) = grade_of(roster, name) else {
    return format!("Sin notas para {name}");
};
if grade >= 11 {
    format!("{name}: {grade}, aprueba")
} else {
    format!("{name}: {grade}, desaprueba")
}
```

Si olvidas el `return` dentro del `else`, no compila: `` `else` clause of `let...else` does not diverge ``. El `else` tiene que salir de la función (o detener el programa); no puede seguir de largo, porque después no habría `grade`. Aquí no sirve `?`: la función devuelve un `String`, no un `Option`.

**Tarea 4.** Con la resta directa, el fondo de 50 000 no alcanza para 75 000:

```text
thread 'task4_pay_a_trip_from_the_class_fund' (…) panicked at src\lib.rs:…:
attempt to subtract with overflow
```

Con el `let else`, Clippy sugiere `?`:

```text
warning: this `let...else` may be rewritten with the `?` operator
…
help: replace it with: `let cost = students.checked_mul(price_each)?;`
```

```rust
let cost = students.checked_mul(price_each)?;
fund.checked_sub(cost)
```

**Autoevaluación.**
1. El tipo le dice que puede no haber respuesta, y el compilador no le deja usar la nota sin revisarlo. Con el 21, nada le avisa, y un 21 puede terminar en un promedio.
2. Porque un `Option<u32>` no es un número: `E0369`, `cannot add {integer} to Option<u32>`. Hay que sacar el valor primero.
3. Los dos salen de la función si no hay valor. `?` devuelve `None` solo, así que solo sirve en funciones que devuelven `Option` (o `Result`, bloque 4). `let else` deja elegir qué devolver, como la línea de «Sin notas».
4. En pruebas, o cuando es imposible que sea `None` y un comentario explica por qué.
5. En `dev`, el programa se detiene con `attempt to subtract with overflow`. En `release`, el resultado da la vuelta (1.2) y el fondo queda con un número enorme y falso.
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
