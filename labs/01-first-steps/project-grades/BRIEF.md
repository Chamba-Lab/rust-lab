# 📋 Brief · Proyecto: calculadora de notas

## La pregunta del dominio
> ¿Puede un error de redondeo cambiar si un alumno aprueba el curso?

## Contexto
En muchas universidades de Perú las notas van de 0 a 20, y el curso se aprueba con 11. La profesora de un curso de Programación lleva las notas en una hoja de cálculo, y cada fin de ciclo recibe reclamos: un alumno sacó la cuenta en su celular y le da 10,5, la hoja de cálculo dice 10, y 10,5 tenía que redondearse a 11. Te pide una biblioteca en Rust que calcule las notas finales, cuánto le falta a cada alumno y las estadísticas de una sección, **sin que un 10,5 se convierta nunca en un 10**.

## Dominio
| Entidad | Reglas |
|---|---|
| Nota de una evaluación | Entero de 0 a 20 |
| Evaluaciones del curso | Cuatro, en este orden: PC1 (20 %), PC2 (20 %), examen parcial (30 %) y examen final (30 %). PC es «práctica calificada» |
| Nota final | El promedio ponderado de las cuatro, redondeado al entero más cercano. Una mitad exacta (10,5) sube (11) |
| Aprobar | Nota final de 11 o más |
| Sección | 10 alumnos, cada uno con su nota final |

```mermaid
flowchart LR
    A["Cuatro notas<br/>de 0 a 20"] --> B["Promedio ponderado<br/>20 · 20 · 30 · 30"]
    B --> C["Redondeo<br/>la mitad sube"]
    C --> D{"¿11 o más?"}
    D -->|Sí| E[Aprueba]
    D -->|No| F[Desaprueba]
```

## Contrato
Una biblioteca de Cargo cuyo paquete se llama **`grades`**, con estas seis funciones públicas. Las notas de una evaluación siempre van en el orden de la tabla.

| Función | Devuelve |
|---|---|
| `final_grade(grades: [u32; 4]) -> u32` | La nota final de `[pc1, pc2, parcial, final]` |
| `is_passing(final_grade: u32) -> bool` | Si esa nota final aprueba |
| `min_final_exam_to_pass(grades_so_far: [u32; 3]) -> u32` | La nota más baja del examen final (0 a 20) con la que el alumno aprueba, dadas `[pc1, pc2, parcial]`. Si ni con 20 aprueba, devuelve **21** |
| `section_average(finals: [u32; 10]) -> f64` | El promedio de las notas finales de la sección, con decimales |
| `passing_count(finals: [u32; 10]) -> u32` | Cuántos alumnos de la sección aprueban |
| `grade_range(finals: [u32; 10]) -> (u32, u32)` | La nota final más baja y la más alta, en ese orden |

Ejemplos:

```rust
final_grade([12, 14, 16, 18])        // 15: 2,4 + 2,8 + 4,8 + 5,4 = 15,4
final_grade([10, 11, 10, 11])        // 11: exactamente 10,5, que sube
is_passing(10)                       // false
min_final_exam_to_pass([10, 10, 10]) // 12: con 12 la nota es 10,6 → 11; con 11, 10,3 → 10
min_final_exam_to_pass([0, 0, 0])    // 21: ni con 20 llega
grade_range([14, 8, 11, 17, 10, 11, 5, 19, 12, 9]) // (5, 19)
```

**Errores:** ninguna función devuelve un error. Todas confían en que quien llama manda notas de 0 a 20; tratar datos inválidos es del bloque 4. El único caso especial es el 21 de `min_final_exam_to_pass`.

## Criterios de aceptación
1. **Dada** una lista de cuatro notas, **cuando** pides la nota final, **entonces** es el promedio ponderado redondeado al entero más cercano, y **toda mitad exacta sube**, también en los casos en que un `f64` daría 10,4999…. → `final_grade_*`
2. **Dada** una nota final, **cuando** preguntas si aprueba, **entonces** aprueba desde 11. → `passing_starts_at_eleven`
3. **Dadas** las tres primeras notas, **cuando** pides la nota mínima del final, **entonces** es la más baja de 0 a 20 que aprueba: 0 si ya aprueba con cualquier nota, 21 si ninguna alcanza. → `min_final_exam_*`
4. **Dadas** las 10 notas finales de una sección, **cuando** pides sus estadísticas, **entonces** el promedio conserva los decimales, el conteo incluye a los que tienen 11, y el rango es `(más baja, más alta)`. → `section_average_*`, `passing_count_*`, `grade_range_*`

Las pruebas están en [`acceptance/tests/acceptance.rs`](acceptance/tests/acceptance.rs). El README dice cómo correrlas contra tu implementación.

## Requisitos no funcionales
| Requisito | Lo enseñó |
|---|---|
| Las firmas son exactamente las del contrato: los tipos de los parámetros y del resultado no cambian | Lab 1.3 |
| La nota final redondea sin perder la mitad, con cualquier combinación de notas | Labs 1.2 y 1.3 |
| Los bordes se tratan bien: 10 y 11, un 20 en el final, un alumno que ya aprobó | Lab 1.4 |
| Ningún índice se sale de su arreglo | Lab 1.5 |
| `cargo test` sin avisos | Lab 1.2 |

## Lo nuevo de este proyecto
Casi todo viene de los labs del bloque. Esto no lo enseñó ninguno:

- **Crear una biblioteca:** el lab 1.1 creó un programa con `cargo new`. Una biblioteca se crea con `--lib`, y `--name` le pone al paquete un nombre distinto del de la carpeta: `cargo new --lib my-grades --name grades`. La plantilla trae una función `add` de ejemplo y una prueba; reemplázalas.
- **Empezar con todo en `todo!()`:** las pruebas de aceptación usan las seis funciones, así que no compilan hasta que existan todas. Escribe primero las seis firmas con `todo!()` como cuerpo, como en los starters, y complétalas una por una.
- **Constantes (`const`), opcional:** `const PASSING_GRADE: u32 = 11;` le da nombre a un valor que no cambia nunca. Se escribe en mayúsculas y siempre con su tipo, y se puede usar en cualquier función del archivo. Las pruebas del 1.5 usan una (`WEEK`).

## Fijo y libre
- **Fijo:** el nombre del paquete (`grades`), las seis firmas, la regla de redondeo y el 21, Rust 1.100.1 y solo la biblioteca estándar.
- **A tu elección:** cómo calculas por dentro, qué funciones privadas agregas, si usas constantes y si escribes tus propias pruebas además de las de aceptación.

## Fuera de alcance
- **Notas inválidas** (un 25, una nota negativa): devolver un error es del bloque 4. Por eso las notas llegan como `u32`, que al menos descarta los negativos.
- **Secciones de otro tamaño:** con arreglos el tamaño es parte del tipo. Las listas de cualquier largo necesitan *slices* (lab 2.5) o `Vec` (lab 4.3).
- **Nombres de alumnos:** los textos son del lab 2.5.
- **Un 21 que no sea un número:** «no alcanza» se representaría mejor con `Option`, del lab 3.5. Aquí es un valor fuera de la escala, y el [`REVIEW.md`](REVIEW.md) discute por qué es una deuda.
