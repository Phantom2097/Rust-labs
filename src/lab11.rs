/*
Используя решение задания 7 перепишите Filter так, чтобы он
использовал замыкание для фильтрации сообщений
передаваемых внутреннему логируя в соответствии с заданным
уровнем логирования
 */

pub trait Logger {
    /// Помещает в лог сообщения заданного уровня.
    fn log(&self, verbosity: u8, message: &str);
}

struct StderrLogger;

impl Logger for StderrLogger {
    fn log(&self, verbosity: u8, message: &str) {
        eprintln!("verbosity={verbosity}: {message}");
    }
}

// TODO: Добавьте определение и реализацию Filter.
struct Filter<L: Logger, F: Fn(u8, &str) -> bool> {
    logger: L,
    filter: F,
}

impl<L: Logger, F: Fn(u8, &str) -> bool> Filter<L, F> {
    fn new(logger: L, filter: F) -> Self {
        Filter { logger, filter }
    }
}

impl<L: Logger, F: Fn(u8, &str) -> bool> Logger for Filter<L, F> {
    fn log(&self, verbosity: u8, message: &str) {
        if (self.filter)(verbosity, message) {
            self.logger.log(verbosity, message);
        }
    }
}

fn main() {
    let logger = Filter::new(StderrLogger, |_verbosity, msg| msg.contains("yikes"));
    logger.log(5, "FYI");
    logger.log(1, "yikes, something went wrong");
    logger.log(2, "uhoh");
}