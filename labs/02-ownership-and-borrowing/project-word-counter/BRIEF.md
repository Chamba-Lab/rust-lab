# 📋 Brief · Proyecto: contador de palabras

## La pregunta del dominio
> ¿Cuenta el analizador lo mismo que una persona, aunque el texto tenga tildes, espacios de más y saltos de línea de Windows?

## Contexto
Una editorial pequeña recibe cuentos para un concurso con un límite de palabras. Hasta ahora los cuenta un script que da números distintos según quién guardó el archivo: un cuento escrito en Windows tiene «líneas de más», y uno con doble espacio después de cada punto tiene «palabras de más». Te piden una biblioteca en Rust que analice un texto como lo haría una persona, y que no copie el texto para hacerlo: los cuentos pueden ser largos, y el análisis solo necesita leerlos.

## Dominio
| Concepto | Reglas |
|---|---|
| Espacio en blanco | Espacios, tabuladores (`\t`) y saltos de línea, en cualquier cantidad |
| Palabra | Todo lo que hay entre espacios en blanco. La puntuación es parte de su palabra: `"hola,"` es una palabra distinta de `"hola"` |
| Línea | Lo que un editor de texto muestra como una línea. Un salto de línea al final del texto no abre una línea nueva, y `\r\n` (el salto de línea de Windows) cuenta como uno solo |
| Largo de una palabra | En caracteres, como cuenta una persona: `"corazón"` tiene 7 |

## Contrato
Una biblioteca de Cargo cuyo paquete se llama **`words`**, con estas cinco funciones públicas. Todas reciben el texto prestado como `&str`.

| Función | Devuelve |
|---|---|
| `word_count(text: &str) -> usize` | Cuántas palabras tiene el texto |
| `line_count(text: &str) -> usize` | Cuántas líneas tiene. Un texto vacío tiene 0 |
| `longest_word(text: &str) -> &str` | La palabra más larga en caracteres, como **porción del mismo texto**. En un empate gana la primera; sin palabras, `""` |
| `occurrences(text: &str, word: &str) -> usize` | Cuántas veces aparece `word` como palabra entera, con las mismas letras, tildes y mayúsculas |
| `average_word_length(text: &str) -> f64` | El largo promedio de las palabras, en caracteres. Sin palabras, `0.0` |

Ejemplos:

```rust
word_count("  hola    mundo  ")             // 2
line_count("primera\nsegunda\n")            // 2
longest_word("corazón palabras")            // "palabras": 8 caracteres contra 7
occurrences("sol solo sol soleado", "sol")  // 2
average_word_length("el niño")              // 3.0
```

**Errores:** no hay. Cualquier `&str` es un texto válido, también el vacío.

## Criterios de aceptación
1. **Dado** un texto con espacios, tabuladores o saltos de línea de más, **cuando** cuentas sus palabras, **entonces** ningún espacio en blanco cuenta como palabra. → `word_count_*`
2. **Dado** un texto, **cuando** cuentas sus líneas, **entonces** coincide con lo que muestra un editor, también si termina en un salto de línea o si viene de Windows. → `line_count_*`
3. **Dado** un texto, **cuando** pides su palabra más larga, **entonces** se mide en caracteres, gana la primera en un empate y nunca incluye un espacio en blanco, ni siquiera un `\r`. → `longest_word_*`
4. **Dados** un texto y una palabra, **cuando** cuentas sus apariciones, **entonces** solo cuentan las palabras enteras e idénticas: `"solo"` no es `"sol"`, ni `"Sol"`, ni `"sol,"`. → `occurrences_count_whole_words_only`
5. **Dado** un texto, **cuando** pides el largo promedio de sus palabras, **entonces** se mide en caracteres, y es `0.0` sin palabras. → `average_word_length_counts_characters`

Las pruebas están en [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs). El README dice cómo correrlas contra tu implementación.

## Requisitos no funcionales
| Requisito | Lo enseñó |
|---|---|
| Ninguna función copia el texto: reciben `&str`, y `longest_word` devuelve una porción del mismo texto, no un `String` | Labs 2.3 y 2.5 |
| Los largos se miden en caracteres, no en bytes | Lab 2.5 |
| Ninguna función recibe la propiedad de un texto que solo lee | Lab 2.2 |
| Los bordes se tratan bien: texto vacío, solo espacios, un empate | Labs 1.4 y 1.5 |
| `cargo test` sin avisos | Lab 1.2 |

## Lo nuevo de este proyecto
- **Caracteres especiales en un texto:** dentro de las comillas, `\n` es un salto de línea, `\t` un tabulador y `\r` el retorno de carro que Windows pone antes de cada `\n`. Las pruebas usan los tres. En un `char` se escriben igual: `'\n'`.
- **Recorrer palabras y líneas:** igual que `for c in text.chars()` recorre caracteres (lab 2.5), `for word in text.split_whitespace()` recorre las palabras, ya sin espacios en blanco, y `for line in text.lines()` recorre las líneas, ya sin su salto de línea. Cada `word` y cada `line` es un `&str`: una porción del texto, sin copias. Puedes usarlos o recorrer los caracteres a mano; las dos formas pasan las pruebas si respetan el contrato.
- **Crear la biblioteca:** como en el 1.P, `cargo new --lib my-words --name words`, y las cinco firmas con `todo!()` para que las pruebas compilen desde el principio.

## Fijo y libre
- **Fijo:** el nombre del paquete (`words`), las cinco firmas, las reglas de la tabla del dominio, Rust 1.100.1 y solo la biblioteca estándar.
- **A tu elección:** cómo recorres el texto, qué funciones privadas agregas y si escribes tus propias pruebas.

## Fuera de alcance
- **Mayúsculas y minúsculas:** `occurrences` distingue `"Sol"` de `"sol"`. Pasar un texto a minúsculas crea un `String` nuevo, y en algunas lenguas cambia el largo; queda para cuando haya colecciones y más práctica con textos.
- **Separar la puntuación:** `"hola,"` y `"hola"` son palabras distintas. Quitar la puntuación bien (¿y los apóstrofos? ¿y `"e-mail"`?) es un problema propio.
- **Leer un archivo:** el texto llega como `&str`. Leerlo del disco puede fallar, y los errores son del bloque 4.
- **Contar cada palabra:** «cuántas veces aparece cada palabra» necesita un mapa, del lab 4.4.
