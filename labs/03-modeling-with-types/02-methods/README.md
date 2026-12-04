# 🧩 3.2 · Métodos

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema | 🛠️ Stack |
|---|---|---|---|
| 1–2 h | 🧩 `challenge` | 🎯 `core` | Rust 1.100.1 · Cargo · edición 2024 |

## 🎯 Objetivos
- Darle comportamiento a un tipo con un bloque `impl` y métodos.
- Elegir cómo recibe cada método a su instancia: `&self` para mirar, `&mut self` para cambiar, `self` para consumirla.
- Crear instancias con una función asociada `new` y usar `Self`.
- Leer los errores del compilador cuando un método pide más de lo que su firma permite.

## 💡 Por qué importa
En el 3.1, el precio de un envío era `shipping_price(&parcel)`: una función suelta que hay que saber que existe. Con métodos se escribe `parcel.shipping_price()`, y el editor te muestra todo lo que un tipo sabe hacer al escribir el punto. Pero lo importante en Rust no es la sintaxis: cada método declara en su firma si solo mira la instancia, si la cambia o si se la queda. Es lo que aprendiste en el bloque 2, aplicado a tus propios tipos.

## 📍 Dónde correr los comandos
En la carpeta `starter/` de este lab:

PowerShell o Bash:

```bash
cd labs/03-modeling-with-types/02-methods/starter
```

Tu trabajo va en [`starter/src/lib.rs`](starter/src/lib.rs). Si quieres comparar, [`solution/`](solution/) tiene la solución.

## 🧠 Conceptos

### `impl`: las funciones de un tipo
Un bloque `impl Tipo { … }` reúne las funciones que pertenecen a ese tipo. Las que tienen `self` como primer parámetro son **métodos** y se llaman con un punto; las que no, son **funciones asociadas** y se llaman con `Tipo::`. Dentro del bloque, `Self` es otro nombre del tipo.

```rust
pub struct Counter {
    value: u32,
}

impl Counter {
    pub fn new(start: u32) -> Self {   // función asociada: Counter::new(5)
        Self { value: start }
    }

    pub fn value(&self) -> u32 {       // método: c.value()
        self.value
    }

    pub fn add(&mut self, amount: u32) {
        self.value += amount;
    }

    pub fn finish(self) -> u32 {
        self.value
    }
}
```

Rust no tiene constructores: `new` es una función asociada común, y llamarla `new` es una convención. En Python se parece a `__init__` y a `self`, pero aquí `self` lleva su tipo de préstamo.

### Tres formas de recibir `self`
| Firma | Qué puede hacer el método | Cómo queda la instancia |
|---|---|---|
| `&self` | Leer los campos | Igual, y se sigue usando |
| `&mut self` | Leer y cambiar los campos | Cambiada, y se sigue usando. La variable tiene que ser `mut` |
| `self` | Quedarse con la instancia (*move*) | Movida: ya no se puede usar |

`c.add(5)` es lo mismo que `Counter::add(&mut c, 5)`: Rust pide prestado `c` solo, con el tipo de préstamo que dice la firma. Elige siempre la forma más débil que alcance: `&self` si solo lees, `&mut self` si cambias y `self` solo si después de llamar al método la instancia no debe usarse más.

### Campos privados
Los campos de `ParkingLot` no llevan `pub`: fuera de `lib.rs`, ni las pruebas ni nadie puede leerlos o cambiarlos, solo usar los métodos. Así nadie puede dejar la playa con más autos que sitios. El lab 3.6 explica la visibilidad completa; por ahora basta con esto: lo que no es `pub` solo se usa dentro de su módulo, que por ahora es el archivo.

## 📚 Documentación
- [The Rust Book, 5.3: Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- [Rust by Example: Associated functions & Methods](https://doc.rust-lang.org/rust-by-example/fn/methods.html)

## 🧭 Escenario

### El código
[`starter/src/lib.rs`](starter/src/lib.rs) es una playa de estacionamiento durante un día. El tipo `ParkingLot` guarda la capacidad, los autos estacionados y lo recaudado, en céntimos. Cada hora **empezada** cuesta `PRICE_PER_HOUR`, 300 céntimos. Los métodos tienen el cuerpo como `todo!()`:

| Función | Qué hace | Tarea |
|---|---|---|
| `ParkingLot::new` | Crea una playa vacía | 1 |
| `free_spaces` | Cuántos sitios libres hay | 1 |
| `park` | Entra un auto, si hay sitio | 2 |
| `leave` | Sale un auto y paga | 3 |
| `fee` | Cuánto paga una estadía (privada) | 3 |
| `close` | Cierra el día y devuelve lo recaudado | 4 |

La línea `#![allow(unused_variables, dead_code)]` apaga los avisos de lo que todavía no se usa; bórrala al terminar.

### Cómo se revisa tu trabajo
[`starter/tests/tasks.rs`](starter/tests/tasks.rs) tiene una prueba por tarea; no lo edites. Córrelas con `cargo test`, o solo las de una tarea con `cargo test task1`. Al principio fallan las cuatro con `not yet implemented`. Las pruebas de las tareas 2 a 4 usan los métodos de las tareas anteriores: resuélvelas en orden.

## ✅ Tareas

### Tarea 1 · Una playa nueva
- [ ] Escribe `new`: una playa con `capacity` sitios, sin autos y sin recaudación. Usa `Self` y la forma corta del 3.1.
- [ ] Escribe `free_spaces`.
- [ ] Corre `cargo test task1`.

**Validado por:** `task1_new_lot_and_free_spaces`

### Tarea 2 · Entra un auto
`park` devuelve `true` si el auto encontró sitio. Si la playa está llena, devuelve `false` y no cambia nada.

🔮 **Predict first:** si la firma fuera `pub fn park(&self) -> bool`, con el mismo cuerpo, ¿qué pasaría? Elige: compila y el auto no se cuenta · compila y funciona igual · no compila.

- [ ] Escribe el cuerpo. Puedes llamar a `self.free_spaces()` desde otro método.
- [ ] Cambia temporalmente `&mut self` por `&self` en la firma y corre `cargo test task2`. Compara con tu predicción y devuelve el `&mut`.
- [ ] Corre `cargo test task2`.

**Validado por:** `task2_park_until_full`

### Tarea 3 · Sale un auto
`leave` recibe los minutos que el auto estuvo y devuelve lo que pagó: cada hora empezada cuesta 300, así que 45 minutos pagan 300 y 61 pagan 600. Lo pagado se suma a la recaudación. Si no hay autos, no cambia nada y devuelve 0.

- [ ] Escribe `fee`, la tarifa de una estadía. No tiene `self`: es una función asociada privada.
- [ ] Escribe `leave` usando `fee`.
- [ ] Corre `cargo test task3`. Si ves `attempt to subtract with overflow`, revisa qué pasa cuando sale un auto de una playa vacía.

**Validado por:** `task3_leave_and_pay`

### Tarea 4 · Cerrar el día
`close` recibe `self`: devuelve lo recaudado y la playa queda consumida.

🔮 **Predict first:** al final de `task4_close_the_day`, después de `lot.close()`, ¿qué pasa si alguien escribe `lot.park();`? Elige: devuelve `true` · devuelve `false` · no compila.

- [ ] Escribe el cuerpo y corre `cargo test task4`.
- [ ] Copia la prueba en un archivo tuyo, `tests/mine.rs`, con `use methods::ParkingLot;` arriba, agrega `lot.park();` al final y corre `cargo test --test mine`.
- [ ] Compara con tu predicción y borra `tests/mine.rs`.

**Validado por:** `task4_close_the_day`

Al final, borra la línea `#![allow(unused_variables, dead_code)]` y corre `cargo test`: las cuatro pruebas en verde y ningún aviso.

## 🔍 Command dissection
| Sintaxis | Qué hace |
|---|---|
| `impl T { … }` | Reúne las funciones y los métodos del tipo `T` |
| `fn f(&self)`, `fn f(&mut self)`, `fn f(self)` | Un método que mira, cambia o consume la instancia |
| `x.f()` | Llama a un método; Rust presta `x` como pide la firma |
| `T::f()` | Llama a una función asociada, sin instancia |
| `Self` | Dentro de `impl`, el tipo `T` |
| `Self::f(…)` | Llama a una función asociada desde dentro de `impl` |
| `cargo test --test mine` | Corre solo las pruebas de `tests/mine.rs` |

## 💼 En proyectos reales
- `new` es una convención tan fuerte que Clippy avisa si un `new()` sin parámetros no viene acompañado de un valor por defecto (`Default`, bloque 5). Con parámetros, como aquí, no hace falta.
- Un método que recibe `self` sirve para dejar claro que algo termina: cerrar un archivo, enviar un mensaje armado, convertir un tipo en otro. Después no se puede usar por error, y lo garantiza el compilador, no una prueba.
- Que los campos sean privados y solo los métodos los cambien es lo que permite prometer reglas como «nunca hay más autos que sitios». En el proyecto del bloque, esa es la idea central.

## 🆘 Pistas
<details><summary>Tarea 2</summary>

1. Si no hay sitios libres, sal con `return false`.
2. Si hay, suma 1 a `self.occupied` y devuelve `true`.
</details>

<details><summary>Tarea 3</summary>

1. `fee`: los minutos divididos entre 60, redondeando hacia arriba con `div_ceil` (3.1), por `PRICE_PER_HOUR`.
2. Dentro de `leave`, una función asociada se llama `Self::fee(minutes)`, no `self.fee(minutes)`.
</details>

## 🎤 Autoevaluación
1. ¿Qué diferencia hay entre `Counter::new(5)` y `c.value()`?
2. ¿Por qué `free_spaces` recibe `&self` y no `&mut self`, si igual compilaría?
3. Después de `lot.close()`, ¿por qué el compilador no deja usar `lot`?
4. ¿Qué garantiza que los campos de `ParkingLot` sean privados?
5. En Python, cualquier método puede cambiar `self`. ¿Qué te dice en Rust la firma de un método antes de leer su cuerpo?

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
pub fn new(capacity: u32) -> Self {
    Self {
        capacity,
        occupied: 0,
        earnings: 0,
    }
}

pub fn free_spaces(&self) -> u32 {
    self.capacity - self.occupied
}
```

**Tarea 2.** Con `&self`, no compila:

```text
error[E0594]: cannot assign to `self.occupied`, which is behind a `&` reference
   |
   |         self.occupied += 1;
   |         ^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be written to
   |
help: consider changing this to be a mutable reference
   |
   |     pub fn park(&mut self) -> bool {
   |                  +++
```

Es la regla del 2.3 aplicada a `self`: lo que te prestan con `&` solo se mira.

```rust
pub fn park(&mut self) -> bool {
    if self.free_spaces() == 0 {
        return false;
    }
    self.occupied += 1;
    true
}
```

Sin la revisión de sitios libres, el tercer auto entra y la prueba falla con su mensaje: `con la playa llena, park devuelve false`.

**Tarea 3.** Sin la revisión de playa vacía, `self.occupied -= 1` con `occupied` en 0 detiene el programa con `attempt to subtract with overflow`: un `u32` no baja de 0. Con `self.fee(minutes)`, no compila: `E0599`, `this is an associated function, not a method`, y el compilador sugiere `Self::fee`.

```rust
pub fn leave(&mut self, minutes: u32) -> u32 {
    if self.occupied == 0 {
        return 0;
    }
    let fee = Self::fee(minutes);
    self.occupied -= 1;
    self.earnings += fee;
    fee
}

fn fee(minutes: u32) -> u32 {
    minutes.div_ceil(60) * PRICE_PER_HOUR
}
```

**Tarea 4.** `self.earnings`. Usar `lot` después de cerrarla no compila:

```text
error[E0382]: borrow of moved value: `lot`
   |
   |     let mut lot = ParkingLot::new(5);
   |         ------- move occurs because `lot` has type `ParkingLot`, which does not implement the `Copy` trait
…
   |     assert_eq!(lot.close(), 1200);
   |                    ------- `lot` moved due to this method call
   |     lot.park();
   |     ^^^ value borrowed here after move
   |
note: `methods::ParkingLot::close` takes ownership of the receiver `self`, which moves `lot`
```

Es el *move* del 2.2: `close` se queda con la playa, igual que una función que recibe un `String`.

**Autoevaluación.**
1. `Counter::new` es una función asociada: no tiene `self` y se llama con el nombre del tipo. `value` es un método: necesita una instancia y se llama con un punto.
2. Porque solo lee. Con `&mut self`, quien la llame necesita una variable `mut` y no puede tener otros préstamos vivos (2.4): pedir más de lo necesario le complica la vida a quien usa el tipo.
3. Porque `close` recibe `self`: la instancia se movió al método, que la soltó al terminar.
4. Que solo el código de su módulo, aquí `lib.rs` y en la práctica los métodos, puede cambiarlos. Si los métodos cuidan la regla «autos ≤ sitios», nadie de fuera puede romperla.
5. Si el método solo mira (`&self`), si cambia la instancia (`&mut self`) o si se la queda (`self`).
</details>

La solución completa está en [`solution/src/lib.rs`](solution/src/lib.rs).
