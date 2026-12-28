use std::collections::HashMap;

use raekna_common::{
    errors::CommonResult, BoundaryPriority, EditAction, EditPosition, RCalculator,
};
use raekna_compute::evaluate;
use raekna_parser::parse;
use raekna_storage::storage::Storage;

#[derive(Debug, Default)]
pub struct Calculator {
    storage: Storage,
}

impl RCalculator for Calculator {
    fn get_all_lines(&self) -> (&[String], &[String]) {
        self.storage.get_lines()
    }

    fn get_line(&self, index: usize) -> CommonResult<(&str, &str)> {
        self.storage.get_line(index)
    }

    fn update_line(&mut self, actions: Vec<EditAction>) {
        self.storage.handle_actions(actions);
        let mut variables = HashMap::new();
        let (contents, results) = self.storage.get_lines_mut();
        results.iter_mut().zip(contents.iter()).for_each(|(r, c)| {
            *r = match parse(c) {
                Ok(ast) => match evaluate(ast, &mut variables) {
                    Ok(res) => res.to_string(),
                    Err(_) => "Error".to_owned(),
                },
                Err(_) if c.trim().is_empty() => String::new(),
                Err(_) => "Error".to_owned(),
            };
        });
    }

    fn get_selection(&self, selection_start: EditPosition, selection_end: EditPosition) -> String {
        self.storage.get_selection(selection_start, selection_end)
    }

    fn get_word_boundaries(
        &self,
        origin: EditPosition,
        priority: BoundaryPriority,
    ) -> Option<(EditPosition, EditPosition)> {
        self.storage.get_word_boundaries(origin, priority)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_exponent_replaces_the_previous_result() {
        let mut calculator = Calculator::default();
        calculator.update_line(vec![EditAction::InsertMultiple(
            EditPosition::new(0, 0),
            "1e2".to_owned(),
        )]);
        assert_eq!(calculator.get_line(0).unwrap(), ("1e2", "100"));

        calculator.update_line(vec![EditAction::InsertMultiple(
            EditPosition::new(0, 3),
            ".5".to_owned(),
        )]);
        assert_eq!(calculator.get_line(0).unwrap(), ("1e2.5", "Error"));

        calculator.update_line(vec![EditAction::Delete {
            selection_start: EditPosition::new(0, 3),
            selection_end: Some(EditPosition::new(0, 5)),
        }]);
        assert_eq!(calculator.get_line(0).unwrap(), ("1e2", "100"));
    }

    #[test]
    fn pasted_invalid_exponents_and_blank_lines() {
        let mut calculator = Calculator::default();
        calculator.update_line(vec![EditAction::InsertMultiple(
            EditPosition::new(0, 0),
            "2E-1.5\n\n   \n2.5e2".to_owned(),
        )]);
        assert_eq!(calculator.get_line(0).unwrap().1, "Error");
        assert_eq!(calculator.get_line(1).unwrap().1, "");
        assert_eq!(calculator.get_line(2).unwrap().1, "");
        assert_eq!(calculator.get_line(3).unwrap().1, "250");
    }
}
