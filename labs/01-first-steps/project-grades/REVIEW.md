# 🔍 Revisión · Proyecto: calculadora de notas

## Orden de lectura
1. [`BRIEF.md`](BRIEF.md): el contrato. Sin él, la referencia es una lista de funciones sin motivo.
2. [`reference/src/lib.rs`](reference/src/lib.rs), de arriba hacia abajo: las constantes primero, porque cada función se apoya en ellas, y después `final_grade`, de la que dependen `is_passing` y `min_final_exam_to_pass`.
3. [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs): mira qué datos eligen las pruebas y por qué. Cada comentario explica el caso que cubre.
4. [`reference/tests/acceptance.rs`](reference/tests/acceptance.rs): un archivo de cinco líneas que hace correr las pruebas de aceptación contra la referencia.

## Decisiones y por qué
| Decisión | Por qué | Lo enseñó |
|---|---|---|
| La nota final se calcula con **enteros**: `nota × peso` en puntos, sumados, y `(puntos + 50) / 100` | Ninguna operación pasa por `f64`, así que 10,5 es exactamente 1050 puntos y redondea a 11. Es la respuesta a la pregunta del dominio (ver Trampas) | Lab 1.3, el IGV en céntimos |
| Los pesos van en una constante `WEIGHTS: [u32; 4]` | Los pesos son una regla del curso, no un detalle del cálculo: si cambian, se cambian en un lugar | Lab 1.5 (arreglos) |
| `final_grade` escribe las cuatro sumas a mano, sin un bucle | Con un `for i in 0..4` que indexa dos arreglos, `cargo clippy` avisa `needless_range_loop`. Cuatro términos fijos se leen igual de bien | Lab 1.5 (su 💼) |
| `min_final_exam_to_pass` prueba las 21 notas posibles con `for` y sale con `return` | Son pocas, y probar cada una reutiliza `final_grade` en vez de despejar una fórmula: la regla de redondeo vive en un solo lugar | Labs 1.3 (`return`) y 1.4 (`for`, `0..=20`) |
| `is_passing` existe aunque sea una comparación | `min_final_exam_to_pass` y `passing_count` la usan: el 11 aparece una sola vez, en `PASSING_GRADE` | Lab 1.3 (funciones pequeñas) |
| `grade_range` empieza con el primer elemento, `(finals[0], finals[0])` | Empezar con un valor inventado, como 0, deja la nota más baja en 0 aunque nadie haya sacado 0 | Lab 1.5 (el mejor día) |
| `section_average` convierte a `f64` **después** de sumar y **antes** de dividir | La suma es exacta con enteros; dividir enteros perdería los decimales | Lab 1.2 (el promedio de tres notas) |

## Trampas encontradas al construirla
- **El `f64` pierde la mitad.** La forma más natural de calcular la nota, `pc1 as f64 * 0.2 + pc2 as f64 * 0.2 + partial as f64 * 0.3 + final_exam as f64 * 0.3` y luego `.round()`, falla en 34 de las 2368 combinaciones de notas que dan exactamente 10,5 (contadas con un programa que las prueba todas). Con `[9, 15, 12, 7]` la suma da `10.499999999999998`, que redondea a 10: el alumno desaprueba con una nota que aprueba. `0.2` y `0.3` no tienen representación exacta en binario, como 1/3 no la tiene en decimal, y los errores pequeños se acumulan. Es el reclamo del [`BRIEF.md`](BRIEF.md).
- **Cambiar el orden de la suma no lo arregla.** `(pc1 + pc2) as f64 * 0.2 + (parcial + final) as f64 * 0.3` sí da 10,5 en esos casos, pero falla en otros: con `[0, 1, 15, 16]` da 9,4999… en vez de 9,5. Por eso las pruebas de aceptación tienen una mitad exacta para cada fórmula con `f64` que se probó, y no solo una.
- **Los comentarios de las pruebas también se revisan.** Un primer caso, `min_final_exam_to_pass([5, 6, 7])`, decía «10,4» en su comentario y en realidad daba 10,3. La prueba pasaba igual, porque los dos son «imposible», pero el caso no probaba el borde que decía probar. Se cambió por `[5, 5, 8]`, que da exactamente 10,4: el valor más alto que todavía no aprueba.
- **Un paquete de pruebas con una dependencia que solo usan las pruebas.** En `acceptance/Cargo.toml`, `grades` puesto en `[dependencies]` daba `warning: unused dependency grades`: la biblioteca de ese paquete no la usa, solo sus pruebas. Va en `[dev-dependencies]`, las dependencias de las pruebas.

## 🔨 Rómpelo tú mismo
Cambia una sola cosa en una copia de la carpeta del proyecto, corre `cargo test` en `reference/` y compara con el fallo real de abajo.

| # | Cambio en `reference/src/lib.rs` | Prueba que se pone en rojo | Fallo real |
|---|---|---|---|
| 1 | `final_grade` con `f64`: `grades[0] as f64 * 0.2 + grades[1] as f64 * 0.2 + grades[2] as f64 * 0.3 + grades[3] as f64 * 0.3`, y `.round() as u32` | `final_grade_of_an_exact_half_never_loses_the_half` y `min_final_exam_is_the_lowest_grade_that_passes` | `left: 10, right: 11` y `left: 8, right: 7` |
| 2 | `final_grade` con `f64` sumando de a pares: `(grades[0] + grades[1]) as f64 * 0.2 + (grades[2] + grades[3]) as f64 * 0.3` | `final_grade_of_an_exact_half_never_loses_the_half` | `left: 9, right: 10` |
| 3 | Sin redondeo: `points / 100` | `final_grade_rounds_to_the_nearest_whole_number`, `final_grade_of_an_exact_half_never_loses_the_half` y `min_final_exam_is_the_lowest_grade_that_passes` | `left: 11, right: 12` |
| 4 | `final_grade > PASSING_GRADE` en `is_passing` | `passing_starts_at_eleven`, `passing_count_counts_grades_of_eleven_or_more` y `min_final_exam_is_the_lowest_grade_that_passes` | `assertion failed: is_passing(11)` |
| 5 | `for final_exam in 0..20` en `min_final_exam_to_pass` | `min_final_exam_is_the_lowest_grade_that_passes` | `left: 21, right: 20` |
| 6 | `(sum / SECTION_SIZE as u32) as f64` en `section_average` | `section_average_keeps_its_decimals` | `se esperaba 11.6, pero salió 11` |
| 7 | `let (mut lowest, mut highest) = (0, 0);` en `grade_range` | `grade_range_is_the_lowest_and_the_highest` | `left: (0, 19), right: (5, 19)` |

## Lo que falta a propósito
- **Validar las notas.** Una nota de 25 da una nota final sin sentido, sin ningún aviso. Una versión real devolvería un error, con `Result`, del bloque 4.
- **El 21 como «no alcanza».** Es un número que se puede sumar o comparar por error, como si fuera una nota. `Option<u32>`, del lab 3.5, haría que el compilador obligue a tratar el caso «no hay nota que alcance».
- **Secciones de cualquier tamaño.** `[u32; 10]` solo acepta secciones de 10. Con un *slice* (lab 2.5), las mismas funciones servirían para cualquier largo.
- **Pruebas unitarias propias.** La referencia solo tiene las de aceptación. En el lab 6.2 aprenderás a poner pruebas de las funciones privadas dentro del mismo archivo.

## Preguntas para discutir el diseño
1. Si mañana el curso pasa a tener tres prácticas en vez de dos, ¿cuántas partes de la referencia cambian? ¿Y del contrato?
2. ¿Por qué el contrato recibe las notas como `u32` y no como `f64`, si una nota final puede tener decimales antes de redondear?
3. `min_final_exam_to_pass` prueba hasta 21 notas. ¿Se podría despejar la nota con una fórmula? ¿Qué ganarías y qué arriesgarías respecto de la regla de redondeo?
4. Una profesora quiere que 10,5 **no** suba. ¿Qué línea cambia, y qué pruebas de aceptación tendrían que cambiar con ella?
5. ¿Qué es más grave en este dominio: que una nota baje por error o que suba por error? ¿Cambia eso cómo escribirías las pruebas?
