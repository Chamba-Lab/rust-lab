# 🔍 Revisión · Proyecto: contador de palabras

## Orden de lectura
1. [`BRIEF.md`](BRIEF.md): sobre todo la tabla del dominio. Cada regla de la tabla tiene una prueba que la defiende.
2. [`reference/src/lib.rs`](reference/src/lib.rs): primero `char_count`, la función privada que todas usan para medir, y después las cinco públicas en orden.
3. [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs): fíjate en `POEM`, un texto guardado en Windows que aparece en casi todos los criterios.
4. [`reference/tests/acceptance.rs`](reference/tests/acceptance.rs): el mismo puente de cinco líneas del 1.P.

## Decisiones y por qué
| Decisión | Por qué | Lo enseñó |
|---|---|---|
| Todas las funciones reciben `&str` | Solo leen el texto: con `&str` aceptan un `String` prestado, una parte de uno o un texto entre comillas, sin copiar nada | Labs 2.3 y 2.5 |
| `longest_word` devuelve `&str`, no `String` | La palabra ya existe dentro del texto: devolver una porción no pide memoria al heap. El compilador sabe que la porción sale de `text` y no deja que `text` se suelte mientras se use | Labs 2.4 y 2.5 |
| Las palabras se recorren con `split_whitespace` | Trata igual uno o diez espacios, tabuladores, `\n` y `\r`. Cortar a mano por `' '` falla con los datos reales del concurso (ver Trampas) | Lab 2.5 (`for` sobre `.chars()`), `BRIEF.md` (Lo nuevo) |
| Las líneas se recorren con `lines` | Sabe que un `\n` final no abre otra línea y que `\r\n` es un solo salto | `BRIEF.md` (Lo nuevo) |
| Una función privada `char_count` mide cada palabra | Medir en caracteres es una regla del dominio, y vive en un solo lugar: `longest_word` y `average_word_length` la comparten | Labs 1.3 y 2.5 |
| `longest_word` compara con `>` | Solo una palabra más larga reemplaza a la mejor: en un empate se queda la primera | Lab 1.5 (el mejor día) |
| `average_word_length` sale antes con `return 0.0` si no hay palabras | 0 / 0 en `f64` es `NaN`, que no es igual a nada | Lab 2.5 (el promedio vacío) |

## Trampas encontradas al construirla
- **Un texto de Windows tiene un `\r` antes de cada `\n`.** Cortando por espacios y por `\n`, el `\r` queda pegado al final de la palabra: `"dos\r"` mide 4 caracteres y empata con `"tres"`. Por eso `POEM` termina cada línea en `\r\n`, y una prueba pide la palabra más larga de `"dos\r\ntres\r\n"`.
- **`"corazón"` y `"palabras"` empatan en bytes.** Las dos ocupan 8 bytes, pero `"corazón"` tiene 7 caracteres. Midiendo con `.len()` y quedándose con la primera en un empate, gana `"corazón"`. El dato está elegido para que medir en bytes falle aunque la regla del empate esté bien.
- **«Aparece» no es «contiene».** `text.matches("sol")` encuentra `"sol"` dentro de `"solo"` y de `"soleado"`: cuenta 4 en vez de 2. El contrato pide palabras enteras, así que se compara cada palabra completa con `==`.
- **Un `'\n'` mal escapado.** Al escribir las mutaciones de la tabla de abajo con un script, un `'\n'` terminó como un salto de línea real dentro de las comillas, y el compilador respondió `character constant must be escaped`. Pasa también al pegar código entre herramientas: si ves ese error, busca un salto de línea partido entre dos comillas.

## 🔨 Rómpelo tú mismo
Cambia una sola cosa en una copia de la carpeta del proyecto, corre `cargo test` en `reference/` y compara con el fallo real de abajo.

| # | Cambio en `reference/src/lib.rs` | Prueba que se pone en rojo | Fallo real |
|---|---|---|---|
| 1 | `word_count` recorre `text.split(' ')` en vez de `split_whitespace()` | `word_count_of_simple_text` y `word_count_ignores_extra_whitespace` | `left: 1, right: 0` y `left: 9, right: 2` |
| 2 | `line_count` cuenta los `'\n'` y suma 1 | `line_count_counts_lines_not_breaks` y `line_count_understands_windows_line_breaks` | `left: 1, right: 0` y `left: 3, right: 2` |
| 3 | `longest_word` mide con `word.len()` | `longest_word_is_measured_in_characters` | `left: "corazón", right: "palabras"` |
| 4 | `longest_word` compara con `>=` | `longest_word_keeps_the_first_on_a_tie` | `left: "sopa", right: "casa"` |
| 5 | `longest_word` recorre `text.split(' ')` | `longest_word_has_no_whitespace_in_it` | `left: "camino,\r\nse", right: "Caminante,"` |
| 6 | `occurrences` cuenta las vueltas de `for _ in text.matches(word)` | `occurrences_count_whole_words_only` | `left: 4, right: 2` |
| 7 | `average_word_length` suma `word.len()` | `average_word_length_counts_characters` | `se esperaba 3, pero salió 4` |

## Lo que falta a propósito
- **Leer el cuento de un archivo.** Abrir un archivo puede fallar (no existe, no es UTF-8), y tratar esos errores es del bloque 4.
- **Contar cada palabra distinta.** «Las 10 palabras más usadas» necesita guardar un contador por palabra: un `HashMap`, del lab 4.4.
- **Ignorar mayúsculas y puntuación.** Las dos cosas obligan a crear textos nuevos o a decidir reglas del idioma; el `BRIEF.md` las deja fuera.
- **Recorrer el texto una sola vez.** `average_word_length` lo recorre dos veces: una para contar palabras y otra para medirlas. Con textos de concurso no importa; con iteradores (lab 4.5) se puede hacer todo en una pasada sin perder claridad.

## Preguntas para discutir el diseño
1. ¿Qué cambiaría en las firmas si `longest_word` devolviera un `String`? ¿Quién pagaría ese costo?
2. Un usuario pide que `"Sol"` y `"sol"` cuenten como la misma palabra. ¿Qué función cambia, y por qué esa versión ya no puede evitar crear textos nuevos?
3. ¿Por qué `longest_word` puede devolver una porción de `text` sin que se arme una referencia colgante como la del 2.3?
4. Un cuento llega con un espacio raro (*non-breaking space*, `\u{a0}`) entre dos palabras. ¿Lo cuenta como separador `split_whitespace`? ¿Cómo lo comprobarías antes de responder?
5. ¿Qué es más grave para el concurso: contar palabras de más o de menos? ¿Cambia eso qué casos probarías primero?
