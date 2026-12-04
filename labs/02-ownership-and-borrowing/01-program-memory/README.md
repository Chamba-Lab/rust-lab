# 💭 2.1 · La memoria de un programa

| ⏱️ Duración | 🧪 Tipo | 🏷️ Tipo de tema |
|---|---|---|
| 45 min–1 h | 💭 `concept` | 🎯 `core` |

## 🎯 Objetivos
- Explicar qué guarda el stack y qué guarda el heap, y por qué un programa necesita los dos.
- Dibujar dónde vive cada parte de un valor de tamaño variable, como un `String`.
- Comparar cómo liberan la memoria C, Python y JavaScript, y Rust, con lo que cuesta cada forma.
- Predecir en qué línea Rust suelta un valor, y qué hace `drop`.

## 💡 Por qué importa
Todo el bloque 2 responde una pregunta: ¿quién libera cada dato? Las reglas de *ownership* (propiedad) y de préstamos parecen caprichos del compilador hasta que ves el problema que resuelven: liberar memoria sin recolector de basura y sin los errores de C. Este lab no tiene código para completar; es el mapa que vas a usar en los cuatro retos que siguen.

## 🧠 Conceptos
Lee **[CONCEPT.md](CONCEPT.md)**. Cubre:
- **Stack y heap:** dos zonas de memoria, una rápida y de tamaño fijo, otra flexible y más lenta.
- **Un `String` por dentro:** una parte fija en el stack que apunta a las letras en el heap.
- **El límite del stack:** qué pasa con un arreglo demasiado grande.
- **Tres formas de liberar el heap:** a mano (C), con un recolector (Python, JavaScript) y con reglas que revisa el compilador (Rust).
- **Soltar un valor (*drop*):** al terminar su alcance, o antes con `drop`.

## 📚 Documentación
- [The Rust Book, 4.1: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), la sección «The Stack and the Heap».
- [The Rust Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html)
- [`std::mem::drop`](https://doc.rust-lang.org/std/mem/fn.drop.html)
- [MDN: Memory management](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management), para comparar con JavaScript.

## 🎤 Autoevaluación
Responde cada pregunta antes de abrir su respuesta.

1. **Una función recibe un `[u32; 7]` y otra un `String`. ¿Dónde vive cada uno, y por qué el `String` no puede vivir entero en el stack?**
   <details><summary>💡 Respuesta</summary>

   El `[u32; 7]` vive entero en el marco de la función: son 28 bytes, conocidos al compilar. El `String` tiene una parte fija de 24 bytes en el stack (dirección, `len` y `capacity`), y sus letras en el heap. Las letras no pueden ir al stack porque su cantidad recién se conoce al correr y puede cambiar, y el marco de una función se reserva completo, con un tamaño fijo, al entrar a ella.
   </details>
2. **En un servicio de Python, la memoria crece toda la tarde aunque el recolector funciona bien. ¿Cómo puede pasar?**
   <details><summary>💡 Respuesta</summary>

   El recolector solo libera lo que nadie alcanza. Si el programa guarda cada pedido en una lista global o en un caché que nunca se vacía, esos datos siguen alcanzables y no se liberan: es una fuga lógica, no un error del recolector. Ningún lenguaje, Rust incluido, protege de guardar datos que ya no necesitas.
   </details>
3. **¿En qué línea se libera la memoria del heap de `report`?**

   ```rust
   fn main() {
       let total: u32 = 10;
       {
           let report = String::from("ventas del día");
           println!("{report}");
       }
       println!("{total}");
   }
   ```
   <details><summary>💡 Respuesta</summary>

   En la llave que cierra el bloque interior, justo después del primer `println!`. Ahí termina el alcance de `report`, su dueño, y Rust la suelta. El segundo `println!` ya corre sin esa memoria reservada. `total` no tiene nada en el heap, y su espacio en el stack se va con el marco de `main`.
   </details>
4. **Un compañero dice: «Rust es rápido porque no libera memoria». ¿Qué le respondes?**
   <details><summary>💡 Respuesta</summary>

   Que Rust sí libera, y antes que un recolector: al terminar el alcance de cada dueño. Lo que no hace es gastar tiempo al correr buscando qué liberar, porque el compilador ya decidió dónde va cada liberación. El costo se paga al compilar y al aprender las reglas, no en la ejecución.
   </details>
5. **¿Por qué el compilador rechaza usar `name` después de `drop(name)`, si en C ese mismo programa compila?**
   <details><summary>💡 Respuesta</summary>

   Porque Rust sabe en cada línea si un valor todavía tiene dueño. Después de `drop(name)`, el valor ya fue soltado, y leerlo sería un uso después de liberar. C no lleva esa cuenta: el programa compila y lee memoria que puede tener cualquier cosa. Rust convierte ese error de ejecución en un error de compilación (`E0382`), que es más barato de encontrar y no llega a producción.
   </details>

## 🔁 Retrospectiva
- ¿Qué entendí?
- ¿Qué sigue confuso?

Cuéntalo en un issue de feedback del lab; mejora este lab y los siguientes.

**Siguiente:** [2.2 · Ownership](../02-ownership/README.md)
