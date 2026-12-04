# 🧩 1.3 · Funciones y expresiones

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Leer y escribir la firma de una función: sus parámetros con tipo y lo que devuelve.
- Distinguir una expresión de una sentencia y explicar qué devuelve una función.
- Usar un bloque `{ … }` como una expresión que produce un valor.
- Partir un cálculo en funciones pequeñas que se llaman entre sí.

## 💡 Por qué importa
En el 1.2 escribiste cuerpos de funciones que ya venían con su firma. Aquí aprendes a escribirlas tú. Las funciones de Rust se parecen a las de Python, pero tienen una regla que no existe en Python ni en JavaScript: el valor que devuelven depende de un punto y coma. Entender esa regla te ahorra el error de compilación más común de las primeras semanas.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/01-first-steps/03-functions-and-expressions/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### Funciones (*functions*)
En Python una función se declara con `def` y sus parámetros no dicen de qué tipo son. En Rust se declara con `fn`, y la **firma** (*signature*), la primera línea, dice el tipo de cada parámetro y, después de `->`, el tipo de lo que devuelve:

```rust
fn seconds_in_minutes(minutes: u32) -> u32 {
    minutes * 60
}
```

Rust deduce el tipo de una variable, pero no los de los parámetros: se escriben siempre. Así, quien llama a la función sabe qué darle y qué recibe sin leer el cuerpo. Una función se llama como en Python, `seconds_in_minutes(5)`, y puede llamar a otras.

Una función sin `pub` delante es **privada** (*private*): solo la usa el código del mismo módulo, que por ahora es el mismo archivo (el lab 3.6 explica los módulos). Con `pub` es **pública**, y la ven quienes usan tu biblioteca, como las pruebas del lab.

### Expresiones y sentencias (*expressions*, *statements*)
Rust divide el código en dos clases. Una **expresión** produce un valor: `5`, `minutes * 60` o `seconds_in_minutes(5)`. Una **sentencia** hace algo y no produce un valor que se pueda usar: `let x = 5;` es una sentencia, y por eso esto no compila:

```rust
let x = (let y = 6); // error: expected expression, found `let` statement
```

Agregarle `;` a una expresión la convierte en sentencia. El cuerpo de una función es una lista de sentencias que puede terminar en una expresión sin `;`, y esa expresión final es el valor que la función devuelve. Es la regla que usaste en el 1.2.

### Bloques como expresiones (*block expressions*)
Las llaves `{ … }` forman un **bloque**, y un bloque también es una expresión: vale lo mismo que su última expresión. Sirve para calcular un valor en varios pasos sin dejar variables sueltas alrededor:

```rust
let total = {
    let subtotal = 250 * 4;
    subtotal + 180
};
// total vale 1180; subtotal ya no existe aquí
```

El cuerpo de una función es justamente un bloque, y por eso devuelve su última expresión.

### Salir antes con `return`
`return valor;` termina la función en ese punto y devuelve `valor`. Al final de una función no hace falta, y en Rust no se acostumbra: se deja la última expresión sola. `return` se usa para salir antes, cuando una condición ya decidió el resultado; el lab 1.4 enseña esas condiciones.

```rust
fn double(n: i32) -> i32 {
    return n * 2;
}
```

## 📚 Documentación
- [The Rust Book, 3.3: Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Rust Reference: Statements and expressions](https://doc.rust-lang.org/reference/statements-and-expressions.html)
- [The Rust Reference: Block expressions](https://doc.rust-lang.org/reference/expressions/block-expr.html)
- [Índice de errores: E0308](https://doc.rust-lang.org/error_codes/E0308.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) calcula la boleta de una tienda de barrio. Todos los montos están en **céntimos** y son enteros: 1000 céntimos son 10 soles. Trae tres funciones públicas con su cuerpo como `todo!()`, y un comentario donde vas a escribir una función tuya:

| Función | Qué devuelve | Tarea |
|---|---|---|
| `line_total` | El total de una línea de la boleta: precio por cantidad | 1 |
| `tax` (la escribes tú) | El IGV (18 %) de un monto | 2 |
| `total_with_tax` | Un subtotal más su IGV | 2 |
| `cash_total` | Lo que se paga en efectivo por una línea | 3 |

La línea `#![allow(unused_variables)]` apaga los avisos de parámetros sin usar; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las tres con `not yet implemented`.

## ✅ Tareas

### Tarea 1 · El total de una línea
`line_total` multiplica el precio de un producto por la cantidad: 4 unidades de 250 céntimos son 1000.

🔮 **Predict first:** si el cuerpo de `line_total` es `unit_price * quantity;`, **con** el punto y coma, ¿qué pasa al correr las pruebas? Elige una opción: la prueba pasa · la función devuelve 0 · no compila · el programa se detiene.

- [ ] Escribe ese cuerpo, con el `;`, y corre `cargo test task1`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja en `line_total` un cuerpo que pase la prueba.
- [ ] Cambia el cuerpo a `return unit_price * quantity;`, también con `;`, y corre otra vez. Piensa por qué esta versión se comporta distinto, y vuelve a la versión sin `return`.

**Validado por:** `task1_total_of_a_receipt_line`

### Tarea 2 · Tu propia función: el IGV
El IGV es el impuesto a las ventas de Perú: el 18 % del monto, **redondeado al céntimo más cercano**. El IGV de 999 céntimos es 179,82, que redondeado da 180. Vas a escribir una función `tax` completa, firma incluida, y a usarla desde `total_with_tax`.

🔮 **Predict first:** si escribes la firma como `fn tax(amount: u32) {`, sin `-> u32`, y el cuerpo calcula bien el impuesto, ¿qué pasa? Elige una opción: funciona igual · devuelve 0 · no compila.

- [ ] Donde dice `// Task 2: write your function tax here.`, escribe la función `tax`: recibe un `amount` de tipo `u32` y devuelve su IGV redondeado. Escríbela primero sin `-> u32`.
- [ ] En `total_with_tax`, devuelve el subtotal más `tax(subtotal)`, y corre `cargo test task2`.
- [ ] Compara lo que muestra con tu predicción.
- [ ] Deja una versión que compile y pase la prueba. `tax` no lleva `pub`: es un detalle interno de la tienda.

**Validado por:** `task2_subtotal_plus_tax`

### Tarea 3 · Lo que se paga en efectivo
Como ya casi no circulan monedas de 1 y 5 céntimos, la tienda cobra en efectivo redondeando el total **hacia abajo** a los 10 céntimos, a favor del cliente: una boleta de 1174 se paga con 1170.

- [ ] Escribe `cash_total` llamando a tus funciones: el total de la línea, con su IGV, redondeado hacia abajo a los 10 céntimos.
- [ ] Corre `cargo test`: las tres pruebas en verde.

**Validado por:** `task3_cash_total_of_a_line`

Al final, borra la línea `#![allow(unused_variables)]` y corre `cargo test`: las tres pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `fn nombre(p: Tipo) -> Tipo { … }` | Declara una función privada con un parámetro y su tipo de retorno |
| `pub fn …` | Declara una función pública, visible fuera del archivo |
| `{ sentencias; expresión }` | Un bloque: vale lo que vale su última expresión |
| `return valor;` | Termina la función y devuelve `valor` |

## 💼 En proyectos reales
- Una regla de negocio como el IGV vive en **una sola función**. Si la tasa cambia, se cambia en un lugar, y cada parte que calcula un total la llama.
- `cargo clippy`, el revisor de estilo que el lab 6.5 enseña, avisa `unneeded return statement` cuando una función termina en `return x;`: un equipo de Rust espera la expresión sola.
- Las funciones pequeñas que solo reciben datos y devuelven un resultado, sin leer archivos ni la hora, son las más fáciles de probar. Por eso las reglas de cálculo se separan del código que habla con el usuario.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. ¿Cómo redondeaste al entero más cercano en el 1.2? Puedes pasar el monto a `f64`, multiplicar por `0.18`, redondear y volver a `u32`.
2. Sin decimales también se puede: multiplica por 18, suma 50 y divide entre 100. ¿Por qué el `+ 50` hace que la división entera redondee?
</details>

<details><summary>Tarea 3</summary>

1. ¿Qué hace la división entera con el resto? `1174 / 10` es 117.
2. Divide entre 10 y vuelve a multiplicar por 10.
</details>

## 🎤 Autoevaluación
1. ¿Por qué Rust te obliga a escribir los tipos en la firma de una función, pero no en cada `let`?
2. Un compañero escribió una función que termina en `total;` y el compilador dice `expected u32, found ()`. Explícale qué significa `()` y qué tiene que cambiar.
3. ¿Qué diferencia hay entre `x + 1` y `x + 1;` dentro de una función?
4. En JavaScript, `a = b = 5` deja las dos variables en 5. ¿Por qué en Rust `let a = let b = 5;` no compila?
5. ¿Cuándo usarías `return` en Rust, si la última expresión ya se devuelve sola?

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué me costó?
- ¿Qué debería reforzar?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

## ✔️ Respuestas verificadas
<details><summary>Ábrelas solo cuando termines las tareas</summary>

Verificado en Windows 11, con PowerShell 5.1 y Git Bash, y Rust 1.100.1.

**Tarea 1.** No compila, y ninguna prueba llega a correr:

```text
error[E0308]: mismatched types
  --> src\lib.rs:11:54
   |
11 | pub fn line_total(unit_price: u32, quantity: u32) -> u32 {
   |        ----------                                    ^^^ expected `u32`, found `()`
   |        |
   |        implicitly returns `()` as its body has no tail or `return` expression
12 |     unit_price * quantity;
   |                          - help: remove this semicolon to return this value
```

Con el `;`, la multiplicación pasa a ser una sentencia y el cuerpo ya no termina en una expresión. Una función así devuelve `()`, el **tipo unidad** (*unit type*): el «nada» de Rust, parecido a `None` en Python o a `undefined` en JavaScript. Pero `()` no es un `u32`, y el compilador lo rechaza antes de correr nada. Lee el mensaje de abajo hacia arriba: la línea 12 dice qué sobra, y la 11 dice que la firma prometía un `u32`. Sin el `;`, la prueba pasa.

`return unit_price * quantity;` sí pasa la prueba: `return` devuelve el valor por su cuenta, y el `;` solo cierra esa sentencia. Funciona, pero al final de una función se prefiere la expresión sola.

**Tarea 2.** No compila, con dos errores:

```text
error[E0308]: mismatched types
  --> src\lib.rs:…:5
   |
   | fn tax(amount: u32) {
   |                    - help: try adding a return type: `-> u32`
   |     (amount * 18 + 50) / 100
   |     ^^^^^^^^^^^^^^^^^^^^^^^^ expected `()`, found `u32`

error[E0277]: cannot add `()` to `u32`
```

Es la trampa de la tarea 1 al revés. Una firma sin `->` promete devolver `()`, y el cuerpo termina en un `u32`. El segundo error es una consecuencia del primero: para quien llama, `tax(subtotal)` devuelve `()`, y un `u32` no se puede sumar con `()`. Cuando hay varios errores, arregla el primero y compila otra vez. La versión correcta:

```rust
fn tax(amount: u32) -> u32 {
    (amount * 18 + 50) / 100
}

pub fn total_with_tax(subtotal: u32) -> u32 {
    subtotal + tax(subtotal)
}
```

`((amount as f64) * 0.18).round() as u32` también pasa la prueba. La versión entera evita los decimales: con dinero, un equipo prefiere no pasar por `f64`.

**Tarea 3.** Las funciones se combinan como en Python: el resultado de una es el argumento de la otra.

```rust
pub fn cash_total(unit_price: u32, quantity: u32) -> u32 {
    let total = total_with_tax(line_total(unit_price, quantity));
    total / 10 * 10
}
```

`total / 10` descarta el resto (1174 / 10 = 117), y `* 10` vuelve a la escala: 1170. Si en vez de eso redondeas al más cercano, la prueba lo detecta: `left: 1180, right: 1170`.

**Autoevaluación.**
1. La firma es un contrato con quien llama: dice qué darle y qué recibe sin leer el cuerpo, y el compilador revisa cada llamada contra ella. Dentro del cuerpo, el tipo de cada `let` se deduce de lo que le asignas sin perder seguridad.
2. `()` es el tipo unidad, lo que devuelve una función cuyo cuerpo no termina en una expresión. El `;` convirtió `total` en una sentencia: hay que quitarlo para que `total` sea la expresión final.
3. `x + 1` es una expresión que vale `x + 1`; si es la última del cuerpo, la función la devuelve. `x + 1;` es una sentencia: calcula el valor y lo descarta.
4. Porque `let b = 5` es una sentencia y no produce un valor que se pueda asignar: el compilador dice `expected expression, found let statement`.
5. Para salir antes de llegar al final, cuando una condición ya decidió el resultado (lab 1.4).
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
