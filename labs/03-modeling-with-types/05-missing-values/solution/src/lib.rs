//! Lab 3.5 · Values that may be missing.
//!
//! The office of a school. Some answers do not always exist: a final exam
//! grade that is enough to pass, a student in a list, money left in the
//! class fund. Each of them is an `Option`. Money is in céntimos.

/// A student and their grade, from 0 to 20.
#[derive(Debug, PartialEq)]
pub struct Student {
    pub name: String,
    pub grade: u32,
}

/// The final grade of a course, as in project 1.P: two quizzes (20 % each),
/// the midterm and the final exam (30 % each), rounded to the nearest whole
/// number.
fn final_grade(grades: [u32; 4]) -> u32 {
    let points = grades[0] * 20 + grades[1] * 20 + grades[2] * 30 + grades[3] * 30;
    (points + 50) / 100
}

/// Task 1: the lowest final exam grade (0 to 20) that gives a final grade of
/// 11 or more, given the first three grades. `None` if not even a 20 is enough.
pub fn min_final_exam(grades: [u32; 3]) -> Option<u32> {
    for exam in 0..=20 {
        if final_grade([grades[0], grades[1], grades[2], exam]) >= 11 {
            return Some(exam);
        }
    }
    None
}

/// Task 2: the grade of the student called `name`, or `None` if there is no
/// such student. Names are compared exactly.
pub fn grade_of(roster: &[Student], name: &str) -> Option<u32> {
    for student in roster {
        if student.name == name {
            return Some(student.grade);
        }
    }
    None
}

/// Task 3: one line of the report: "Ana: 15, aprueba", "Luis: 9, desaprueba",
/// or "Sin notas para Eva" if the student is not in the roster.
pub fn report_line(roster: &[Student], name: &str) -> String {
    let Some(grade) = grade_of(roster, name) else {
        return format!("Sin notas para {name}");
    };
    if grade >= 11 {
        format!("{name}: {grade}, aprueba")
    } else {
        format!("{name}: {grade}, desaprueba")
    }
}

/// Task 4: what is left in the class fund after paying a trip of `price_each`
/// for each of `students`. `None` if the fund is not enough, or if the cost
/// is too large to compute in a `u32`.
pub fn fund_after_trip(fund: u32, students: u32, price_each: u32) -> Option<u32> {
    let cost = students.checked_mul(price_each)?;
    fund.checked_sub(cost)
}
