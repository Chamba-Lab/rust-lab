//! Project 1.P · A grade calculator for a university course.
//!
//! Grades use the Peruvian scale: whole numbers from 0 to 20, and a final grade
//! of 11 or more passes. Every function trusts its caller to send grades in
//! that range: rejecting bad input needs the error handling of block 4.

/// How many students a section has. The statistics take arrays of this size.
pub const SECTION_SIZE: usize = 10;

/// The weight of each evaluation, in percent: PC1, PC2, midterm, final exam.
const WEIGHTS: [u32; 4] = [20, 20, 30, 30];

/// The lowest final grade that passes.
const PASSING_GRADE: u32 = 11;

/// Returned by `min_final_exam_to_pass` when not even a 20 is enough.
pub const IMPOSSIBLE: u32 = 21;

/// The final grade from `[pc1, pc2, midterm, final_exam]`: the weighted average,
/// rounded to the nearest whole number, with an exact half rounded up.
///
/// It adds whole points (grade × weight in percent) and rounds with whole
/// numbers, so 10.5 is exactly 10.5 and never 10.4999… as with `f64`.
pub fn final_grade(grades: [u32; 4]) -> u32 {
    let points = grades[0] * WEIGHTS[0]
        + grades[1] * WEIGHTS[1]
        + grades[2] * WEIGHTS[2]
        + grades[3] * WEIGHTS[3];
    (points + 50) / 100
}

/// Whether a final grade passes the course.
pub fn is_passing(final_grade: u32) -> bool {
    final_grade >= PASSING_GRADE
}

/// The lowest final exam grade (0 to 20) that makes the course pass, given
/// `[pc1, pc2, midterm]`. Returns `IMPOSSIBLE` (21) when not even a 20 passes.
pub fn min_final_exam_to_pass(grades_so_far: [u32; 3]) -> u32 {
    for final_exam in 0..=20 {
        let grades = [
            grades_so_far[0],
            grades_so_far[1],
            grades_so_far[2],
            final_exam,
        ];
        if is_passing(final_grade(grades)) {
            return final_exam;
        }
    }
    IMPOSSIBLE
}

/// The average of the final grades of a section, with its decimals.
pub fn section_average(finals: [u32; SECTION_SIZE]) -> f64 {
    let mut sum = 0;
    for grade in finals {
        sum += grade;
    }
    sum as f64 / SECTION_SIZE as f64
}

/// How many students of a section pass.
pub fn passing_count(finals: [u32; SECTION_SIZE]) -> u32 {
    let mut count = 0;
    for grade in finals {
        if is_passing(grade) {
            count += 1;
        }
    }
    count
}

/// The lowest and the highest final grade of a section, as `(lowest, highest)`.
pub fn grade_range(finals: [u32; SECTION_SIZE]) -> (u32, u32) {
    let (mut lowest, mut highest) = (finals[0], finals[0]);
    for grade in finals {
        if grade < lowest {
            lowest = grade;
        }
        if grade > highest {
            highest = grade;
        }
    }
    (lowest, highest)
}
