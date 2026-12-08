use std::{
    fmt,
    ops::{Index, IndexMut},
};

pub trait MatNum:
    Copy
    + fmt::Debug
    + fmt::Display
    + num_traits::Num
    + num_traits::NumAssign
    + num_traits::NumRef
    + num_traits::NumAssignRef
    + num_traits::Signed
    + PartialOrd
{
}
impl<T> MatNum for T where
    T: Copy
        + fmt::Debug
        + fmt::Display
        + num_traits::Num
        + num_traits::NumAssign
        + num_traits::NumRef
        + num_traits::NumAssignRef
        + num_traits::Signed
        + PartialOrd
{
}

pub struct Matrix<T>
where
    T: MatNum,
{
    /// row-major storage (i.e. a whole row, then the next row, ...)
    data: Box<[T]>,
    rows: usize,
    cols: usize,
    column_label: Option<Box<dyn Fn(usize) -> String>>,
}

impl<T> Matrix<T>
where
    T: MatNum,
{
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self {
            data: std::iter::repeat_n(T::zero(), rows * cols).collect(),
            rows,
            cols,
            column_label: None,
        }
    }

    pub fn set_column_label(&mut self, column_label: Box<dyn Fn(usize) -> String>) {
        self.column_label = Some(column_label);
    }

    fn column_label(&self, col: usize) -> String {
        match &self.column_label {
            Some(l) => l(col),
            None => column_label(col),
        }
    }

    #[inline(always)]
    pub fn row(&self, row: usize) -> &[T] {
        let offset = row * self.cols;
        &self.data[offset..offset + self.cols]
    }

    #[inline(always)]
    pub fn row_mut(&mut self, row: usize) -> &mut [T] {
        let offset = row * self.cols;
        &mut self.data[offset..offset + self.cols]
    }

    /// Swap `row_a` and `row_b`
    fn ge_swap(&mut self, row_a: usize, row_b: usize) {
        assert_ne!(row_a, row_b);
        assert!(row_a < self.rows);
        assert!(row_b < self.rows);

        let (row_a, row_b) = (row_a.min(row_b), row_a.max(row_b));

        let offset_a = row_a * self.cols;
        let offset_b = row_b * self.cols;

        let (slice_a, slice_b) = self.data.split_at_mut(offset_b);
        slice_a[offset_a..offset_a + self.cols].swap_with_slice(&mut slice_b[0..self.cols]);
    }

    /// Multiply all values in `row` by `factor`
    fn ge_mult(&mut self, row: usize, factor: T) {
        assert!(row < self.rows);
        assert!(!factor.is_zero());

        for val in self.row_mut(row) {
            *val *= factor;
        }
    }

    /// Add `row_a` * `factor` to `row_b`
    fn ge_mult_add(&mut self, row_a: usize, factor: T, row_b: usize) {
        assert_ne!(row_a, row_b);
        assert!(row_a < self.rows);
        assert!(row_b < self.rows);
        assert!(!factor.is_zero());

        let offset_a = row_a * self.cols;
        let offset_b = row_b * self.cols;

        for col in 0..self.cols {
            self.data[offset_b + col] += factor * self.data[offset_a + col];
        }
    }

    /// Find the first non-zero column in a row
    pub fn pivot(&self, row: usize) -> Option<usize> {
        assert!(row < self.rows);

        let offset = row * self.cols;
        (0..self.cols).find(|&col| !self.data[offset + col].is_zero())
    }

    /// Reduce the size of the matrix without deallocating data
    fn shrink_rows(&mut self, new_rows: usize) {
        assert!(new_rows <= self.rows);

        self.rows = new_rows;
    }

    /// Convert into row echelon form
    ///
    /// # Row Echelon Form
    ///
    /// ## Terms
    ///
    /// - **pivot**: the leftmost non-zero entry in a non-zero row
    ///
    /// ## Conditions
    ///
    /// - All zero rows are at the bottom
    /// - Each row's pivot is to the right of the above row's pivot
    /// - (Sometimes) pivots must be 1
    ///
    /// ## Return
    /// Returns a vector of the pivots per-row
    ///
    #[allow(clippy::needless_range_loop)]
    pub fn forward_elim(&mut self, verbose: bool) -> Vec<usize> {
        let mut pivots = (0..self.rows)
            .map(|row| self.pivot(row))
            .collect::<Vec<_>>();

        // ensure a single pivot per column
        for col in 0..self.cols {
            'RowA: for row_a in 0..self.rows {
                match pivots[row_a] {
                    Some(pivot) => {
                        if pivot != col {
                            continue;
                        }
                    }
                    None => continue,
                }

                for row_b in row_a + 1..self.rows {
                    match pivots[row_b] {
                        Some(pivot) => {
                            if pivot != col {
                                continue;
                            }
                        }
                        None => continue,
                    }

                    let val_a = self[(row_a, col)];
                    let val_b = self[(row_b, col)];

                    let different_signs = val_a.signum() != val_b.signum();
                    let sign_factor = if different_signs { -T::one() } else { T::one() };
                    let val_a = val_a.abs();
                    let val_b = val_b.abs();

                    if val_a == val_b {
                        self.ge_mult_add(row_a, -sign_factor, row_b);
                        pivots[row_b] = self.pivot(row_b);
                    } else if (val_a % val_b).is_zero() {
                        self.ge_mult_add(row_b, val_a / val_b * -sign_factor, row_a);
                        pivots[row_a] = self.pivot(row_a);
                        // we need to re-check whether this row_a col is useful
                        match pivots[row_a] {
                            Some(pivot) => {
                                if pivot != col {
                                    continue 'RowA;
                                }
                            }
                            None => continue 'RowA,
                        }
                    } else if (val_b % val_a).is_zero() {
                        self.ge_mult_add(row_a, val_b / val_a * -sign_factor, row_b);
                        pivots[row_b] = self.pivot(row_b);
                    } else {
                        todo!(
                            "Other pivot elimination {} {}, final state:\n{}",
                            val_a,
                            val_b,
                            self
                        );
                    }
                }
            }
        }

        for row in 0..self.rows {
            let coord = match pivots[row] {
                Some(col) => (row, col),
                None => continue,
            };
            if self[coord] < T::zero() {
                self.ge_mult(row, -T::one());
            }
        }

        if verbose {
            println!("Pivot-isolated:\n{}", self);
        }

        // sort pivots
        let mut pivot_indices = pivots.into_iter().enumerate().collect::<Vec<_>>();
        pivot_indices.sort_by_key(|(_, pivot)| pivot.unwrap_or(usize::MAX));

        //println!("pivot_indices: {:?}", pivot_indices);

        // track current position of each orig. row
        let mut index_map = (0..pivot_indices.len()).collect::<Vec<_>>();
        let mut index_reverse_map = index_map.clone();

        // index_map[orig] -> current
        // index_reverse_map[current] -> orig

        // perform needed swaps
        for (goal_idx, (source_idx, _)) in pivot_indices.into_iter().enumerate() {
            let source_idx_real = index_map[source_idx];
            let at_goal_idx = index_reverse_map[goal_idx];

            if source_idx_real == goal_idx {
                continue;
            }

            //println!("Swapping {} and {}", source_idx_real, goal_idx_real);
            self.ge_swap(source_idx_real, goal_idx);
            index_map[source_idx] = goal_idx;
            index_map[at_goal_idx] = source_idx_real;
            index_reverse_map[goal_idx] = source_idx;
            index_reverse_map[source_idx_real] = at_goal_idx;
            //println!("{}", self);
        }

        let sorted_pivots: Vec<_> = (0..self.rows).map(|i| self.pivot(i)).collect();
        assert!(
            sorted_pivots.windows(2).all(|w| w[0] <= w[1]),
            "Pivots are not sorted: {:?}",
            sorted_pivots
        );

        if verbose {
            println!("Pivot-sorted:\n{}", self);
        }

        let mut pivots = vec![];

        for row in 0..self.rows {
            match self.pivot(row) {
                Some(pivot) => pivots.push(pivot),
                None => {
                    self.shrink_rows(row);
                    break;
                }
            }
        }

        if verbose {
            println!("Truncated:\n{}", self);
        }

        pivots
    }

    /// Convert into reduced row echelon form
    ///
    /// # Row Echelon Form
    ///
    /// ## Terms
    ///
    /// - **pivot**: the leftmost non-zero entry in a non-zero row
    ///
    /// ## Conditions
    ///
    /// - All zero rows are at the bottom
    /// - Each row's pivot is to the right of the above row's pivot
    /// - (Sometimes) pivots must be 1
    /// - Each pivot is the only non-zero value in its column
    pub fn backward_elim(&mut self, verbose: bool) {
        for row_a in (0..self.rows).rev() {
            let Some(pivot_col) = self.pivot(row_a) else {
                continue;
            };

            let pivot_val = self[(row_a, pivot_col)];
            //println!("\nSweeping row {row_a} with pivot col {pivot_col} and pivot_val {pivot_val}");
            if pivot_val > T::one() {
                // try to normalize
                'Norm: {
                    for col in (pivot_col + 1)..self.cols {
                        let col_val = self[(row_a, col)];
                        // make sure dividing won't lose any data
                        if ((col_val / pivot_val) * pivot_val) != col_val {
                            //println!("warning: cannot normalize row {row_a}");
                            break 'Norm;
                        }
                    }

                    for col in pivot_col..self.cols {
                        self[(row_a, col)] /= pivot_val;
                    }
                }
            }
            let pivot_val = self[(row_a, pivot_col)];

            for row_b in 0..row_a {
                let in_pivot_col = self[(row_b, pivot_col)];
                if !in_pivot_col.is_zero() {
                    if !(in_pivot_col % pivot_val).is_zero() {
                        println!("warning cannot sweep {row_a} into {row_b}");
                        continue;
                    }

                    self.ge_mult_add(row_a, -in_pivot_col / pivot_val, row_b);
                }
            }
        }

        if verbose {
            println!("Swept:\n{}", self);
        }
    }
}

impl<T> Index<(usize, usize)> for Matrix<T>
where
    T: MatNum,
{
    type Output = T;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        assert!(index.0 < self.rows);
        assert!(index.1 < self.cols);

        &self.data[index.0 * self.cols + index.1]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T>
where
    T: MatNum,
{
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        assert!(index.0 < self.rows);
        assert!(index.1 < self.cols);

        &mut self.data[index.0 * self.cols + index.1]
    }
}

fn column_label(mut n: usize) -> String {
    let mut result = String::new();

    loop {
        let remainder = n % 26;
        result.push((b'A' + remainder as u8) as char);

        if n < 26 {
            break;
        }

        n = n / 26 - 1;
    }

    result.chars().rev().collect()
}

impl<T> fmt::Display for Matrix<T>
where
    T: MatNum,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn fmt_width<T: fmt::Display>(v: T) -> usize {
            format!("{v}").len()
        }

        macro_rules! maybe_fancy {
            ($e:expr) => {
                if f.alternate() {
                    "".to_owned()
                } else {
                    $e.to_owned()
                }
            };
        }

        if self.rows == 1 {
            write!(f, "[")?;
            for &val in &self.data {
                if val.is_zero() {
                    write!(
                        f,
                        " {}{}{}",
                        maybe_fancy!(super::fg_string((180, 180, 180).into())),
                        val,
                        maybe_fancy!(super::RESET)
                    )?;
                } else {
                    write!(f, " {}", val)?;
                }
            }
            writeln!(f, " ]")?;
        } else {
            let labels: Vec<_> = (0..self.cols).map(|col| self.column_label(col)).collect();
            let widths: Vec<_> = (0..self.cols)
                .map(|col| {
                    (0..self.rows)
                        .map(|row| fmt_width(self[(row, col)]))
                        .max()
                        .unwrap()
                        .max(labels[col].len())
                })
                .collect();

            write!(f, " ")?;
            for col in 0..self.cols - 1 {
                //write!(f, " {}", alpha.chars().nth(col).unwrap())?;
                let padding = widths[col] - labels[col].len() + 1;
                for _ in 0..padding {
                    write!(f, " ")?;
                }
                write!(f, "{}", labels[col])?;
            }
            writeln!(f)?;

            for row in 0..self.rows {
                let offset = row * self.cols;
                if row == 0 {
                    write!(f, "⌈")?;
                } else if row == self.rows - 1 {
                    write!(f, "⌊")?;
                } else {
                    write!(f, "|")?;
                }
                for (col, &val) in self.data[offset..offset + self.cols].iter().enumerate() {
                    let padding = widths[col] - fmt_width(val);
                    for _ in 0..padding {
                        write!(f, " ")?;
                    }

                    if val.is_zero() {
                        write!(
                            f,
                            " {}{}{}",
                            maybe_fancy!(super::fg_string((100, 100, 100).into())),
                            val,
                            maybe_fancy!(super::RESET)
                        )?;
                    } else {
                        write!(f, " {}", val)?;
                    }
                }
                if row == 0 {
                    writeln!(f, " ⌉")?;
                } else if row == self.rows - 1 {
                    writeln!(f, " ⌋")?;
                } else {
                    writeln!(f, " |")?;
                }
            }
        }

        Ok(())
    }
}
