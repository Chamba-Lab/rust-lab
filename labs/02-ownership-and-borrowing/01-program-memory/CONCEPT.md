# 🧠 La memoria de un programa: conceptos

## El problema
En el bloque 1 todo dato tuvo un tamaño que el compilador conocía de antemano: un `u32` ocupa 4 bytes, un `[u32; 7]` ocupa 28, una tupla `(u32, u32)` ocupa 8. Por eso el 1.5 no pudo recibir «una lista de cualquier largo», y el 1.P tuvo que fijar las secciones en 10 alumnos.

Los programas reales no funcionan así. El nombre que escribe una persona puede tener 3 letras o 300, y la lista de pedidos de una tienda crece durante el día. El programa necesita pedir memoria **mientras corre**, de un tamaño que recién entonces conoce, y devolverla cuando ya no la usa. Quién decide cuándo devolverla es la pregunta que separa a Rust de los lenguajes que ya conoces.

## Dos zonas de memoria: el stack y el heap
Un programa en ejecución guarda sus datos en dos zonas con reglas distintas.

**El stack** (*pila*) funciona como una pila de platos: lo último que se pone es lo primero que se saca. Cada vez que llamas a una función, se apila un bloque con sus parámetros y variables locales, llamado **marco** (*stack frame*). Cuando la función termina, su marco se saca entero, de una vez. Apilar y desapilar es muy rápido, pero solo sirve para datos de tamaño conocido al compilar, porque el marco se reserva completo al entrar a la función.

**El heap** (*montículo*) es una bodega grande y desordenada. El programa pide un espacio del tamaño que necesita, el **asignador** (*allocator*) busca un hueco libre y le devuelve su dirección. Ese espacio queda reservado hasta que alguien avise que ya no se usa. Pedir y devolver es más lento que en el stack, pero el tamaño puede decidirse mientras el programa corre.

La analogía se rompe en un punto: en el heap no hay un orden para sacar las cosas. Nadie sabe solo, por el lugar donde están, cuándo un espacio dejó de servir. Ese es todo el problema.

## Cómo se ve en Rust
Un texto que puede crecer, `String` (el lab 2.5 lo enseña), usa las dos zonas a la vez:

```rust
fn main() {
    let count: u32 = 3;                  // 4 bytes, en el marco de main
    let name = String::from("Rosa");     // 24 bytes en el marco de main, y las letras en el heap
}   // aquí termina main: se libera la memoria de name en el heap, y se saca el marco
```

`count` vive entero en el stack. `name` tiene dos partes: en el stack, un bloque fijo de 24 bytes (en una computadora de 64 bits) con tres números: la dirección de las letras en el heap, cuántos bytes ocupan sus letras (`len`, 4; el 2.5 explica por qué no siempre es lo mismo que el número de letras) y cuánto espacio reservó (`capacity`, 4). Las letras mismas están en el heap, porque su cantidad puede cambiar. Medido con `std::mem::size_of` en Rust 1.100.1: `u32` = 4, `[u32; 7]` = 28, `(u32, u32)` = 8, `usize` = 8 y `String` = 24, siempre 24, diga lo que diga el texto.

```mermaid
flowchart LR
    subgraph S["Stack: marco de main"]
        C["count = 3"]
        N["name<br/>dirección · len 4 · capacity 4"]
    end
    subgraph H["Heap"]
        L["R o s a"]
    end
    N -->|Apunta a| L
```

Fíjate en la flecha: el bloque del stack sabe dónde están las letras. Cuando `name` deja de existir, alguien tiene que seguir esa flecha y devolver ese espacio al asignador.

### El stack tiene un límite
El stack de cada hilo es chico: la documentación de Rust fija en 2 MiB el de los hilos que crea un programa ([`std::thread`](https://doc.rust-lang.org/std/thread/index.html#stack-size)), y el del hilo principal depende del sistema. Un arreglo de 10 millones de bytes como variable local no cabe:

```rust
fn main() {
    let sales = [0u8; 10_000_000];
    println!("{}", sales[9_999_999]);
}
```

```text
thread 'main' (…) has overflowed its stack
```

Es un **desborde de pila** (*stack overflow*). En la máquina de verificación el programa se detuvo antes de imprimir nada, porque el marco de `main` se reserva completo al entrar. Los datos grandes, o de tamaño variable, van al heap.

## Quién devuelve la memoria del heap
Hay tres respuestas, y cada lenguaje elige una.

**A mano, como en C.** El programa pide memoria con `malloc` y la devuelve con `free`. Quien programa decide cuándo, y el compilador no revisa nada. Los errores típicos tienen nombre:
- **Fuga de memoria** (*memory leak*): nunca llamar a `free`. El programa ocupa cada vez más memoria.
- **Uso después de liberar** (*use after free*): leer un espacio ya devuelto, que quizás ya tiene datos de otra parte del programa.
- **Liberar dos veces** (*double free*): devolver el mismo espacio dos veces, lo que puede corromper al asignador.

Estos errores no son solo fallas: son la puerta de entrada de muchos ataques. El proyecto Chromium, el de Google Chrome, informa que alrededor del 70 % de sus errores de seguridad graves son problemas de seguridad de memoria ([Chromium: Memory safety](https://www.chromium.org/Home/chromium-security/memory-safety/)).

**Con un recolector de basura, como en Python y JavaScript.** Un **recolector de basura** (*garbage collector*) corre junto a tu programa y libera lo que ya nadie puede alcanzar. Python cuenta cuántas referencias apuntan a cada objeto (*reference counting*) y lo libera cuando la cuenta llega a cero; además, su módulo `gc` busca de vez en cuando grupos de objetos que se apuntan entre sí y que nadie más alcanza ([Python: `gc`](https://docs.python.org/3/library/gc.html)). Los motores de JavaScript recorren todo lo alcanzable desde las variables del programa y liberan el resto ([MDN: Memory management](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management)). No hay `free` olvidados, pero el recolector consume tiempo y memoria propios, y decide él cuándo trabaja.

**Con reglas que revisa el compilador, como en Rust.** Rust no tiene recolector ni `free` a mano. Cada valor tiene un **dueño** (*owner*), una variable, y cuando el dueño termina su **alcance** (*scope*), el bloque `{ … }` donde se declaró, Rust libera el valor. El compilador sabe al compilar dónde termina cada alcance, así que escribe él la liberación en ese punto exacto. A eso se le llama **soltar** un valor (*drop*) ([The Rust Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html)).

```rust
fn main() {
    let total: u32 = 0;
    {
        let inner = String::from("temporal");
        // aquí se puede usar inner
    }   // fin del alcance de inner: Rust suelta el String y libera sus letras del heap
    // aquí inner ya no existe; total sigue vivo hasta el final de main
}
```

## Soltar antes de tiempo: `drop`
A veces quieres liberar algo antes de que termine el bloque, como un dato grande que ya no necesitas. La función `drop` de la biblioteca estándar suelta un valor en ese momento ([`std::mem::drop`](https://doc.rust-lang.org/std/mem/fn.drop.html)). Después, ese nombre ya no se puede usar, y el compilador lo revisa:

```rust
let name = String::from("Rosa");
drop(name);
println!("{name}");
```

```text
error[E0382]: borrow of moved value: `name`
```

El compilador se negó a compilar un uso después de liberar: el error que en C aparece al correr, si aparece, en Rust no pasa de la compilación. Las palabras *moved* y *borrow* del mensaje son los temas de los labs 2.2 y 2.3.

## Comparado con lo que ya conoces
| | C | Python y JavaScript | Rust |
|---|---|---|---|
| Quién libera el heap | Quien programa, con `free` | El recolector, cuando él decide | El código que el compilador agrega al final de cada alcance |
| Cuándo se libera | Cuando se llama a `free` | En algún momento después del último uso | Exactamente al terminar el alcance del dueño, o en un `drop` |
| Costo al correr | Ninguno extra | El trabajo del recolector | Ninguno extra |
| Uso después de liberar | Compila y falla, o no, al correr | No puede pasar | No compila |
| Lo que pagas | Errores de memoria | Pausas y memoria del recolector | Aprender las reglas del dueño: el resto del bloque 2 |

## Ideas equivocadas comunes
- **«El stack es para números y el heap para lo grande.»** Lo que decide es si el tamaño se conoce al compilar. Un `[u8; 1000]` vive en el stack; un `String` vacío tiene su parte fija en el stack y pide heap cuando le agregas texto.
- **«Rust no tiene recolector, así que hay que liberar a mano.»** No escribes ningún `free`: el compilador pone la liberación por ti, en un lugar que conoce al compilar ([The Rust Book, 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)).
- **«Con un recolector no hay fugas.»** Un recolector libera lo que nadie alcanza. Una lista global que crece sin parar sigue alcanzable, y ocupa memoria para siempre igual que una fuga.
- **«Los arreglos del bloque 1 se guardaban en el heap.»** Un `[u32; 7]` tiene un tamaño fijo y vive entero en el marco de la función. Por eso pasarlo a una función copia sus 28 bytes.

## Fuentes
- [The Rust Book, 4.1: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html): stack y heap, alcance y liberación automática.
- [The Rust Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html): cuándo se suelta cada valor.
- [`std::mem::drop`](https://doc.rust-lang.org/std/mem/fn.drop.html): soltar un valor antes de tiempo.
- [`std::thread`, Stack size](https://doc.rust-lang.org/std/thread/index.html#stack-size): 2 MiB por hilo creado.
- [Python: el módulo `gc`](https://docs.python.org/3/library/gc.html): conteo de referencias y ciclos.
- [MDN: Memory management](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management): el recolector de JavaScript.
- [Chromium: Memory safety](https://www.chromium.org/Home/chromium-security/memory-safety/): el 70 % de los errores graves de seguridad.
