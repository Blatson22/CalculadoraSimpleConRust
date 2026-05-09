use eframe::egui;

#[derive(Clone, Copy, PartialEq)]
enum Operacion {
    Suma,
    Resta,
    Multiplicacion,
    Division,
    Ninguna,
}

struct Calculadora {
    display: String,
    primer_numero: f64,
    operacion: Operacion,
    esperando_segundo: bool,
    resultado_mostrado: bool,
}

impl Default for Calculadora {
    fn default() -> Self {
        Self {
            display: String::from("0"),
            primer_numero: 0.0,
            operacion: Operacion::Ninguna,
            esperando_segundo: false,
            resultado_mostrado: false,
        }
    }
}

impl Calculadora {
    fn nuevo() -> Self {
        Self::default()
    }

    fn presionar_numero(&mut self, digito: char) {
        if self.resultado_mostrado {
            self.display.clear();
            self.resultado_mostrado = false;
        }

        if self.esperando_segundo {
            self.display.clear();
            self.esperando_segundo = false;
        }

        if self.display == "0" && digito != '.' {
            self.display.clear();
        }

        if digito == '.' && self.display.contains('.') {
            return;
        }

        self.display.push(digito);
    }

    fn presionar_operacion(&mut self, op: Operacion) {
        if let Some(valor) = self.display.parse::<f64>().ok() {
            if self.operacion != Operacion::Ninguna && !self.esperando_segundo {
                self.calcular();
            }
            self.primer_numero = valor;
        }
        self.operacion = op;
        self.esperando_segundo = true;
        self.resultado_mostrado = false;
    }

    fn calcular(&mut self) {
        if self.operacion == Operacion::Ninguna {
            return;
        }

        let segundo_numero = self.display.parse::<f64>().unwrap_or(0.0);
        let resultado = match self.operacion {
            Operacion::Suma => self.primer_numero + segundo_numero,
            Operacion::Resta => self.primer_numero - segundo_numero,
            Operacion::Multiplicacion => self.primer_numero * segundo_numero,
            Operacion::Division => {
                if segundo_numero == 0.0 {
                    self.display = String::from("Error");
                    self.operacion = Operacion::Ninguna;
                    self.resultado_mostrado = true;
                    return;
                }
                self.primer_numero / segundo_numero
            }
            Operacion::Ninguna => return,
        };

        // Formatear resultado: entero sin decimales, flotante con hasta 10 decimales
        if resultado.fract() == 0.0 {
            self.display = format!("{}", resultado as i64);
        } else {
            self.display = format!("{:.10}", resultado)
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
        }

        self.operacion = Operacion::Ninguna;
        self.resultado_mostrado = true;
        self.esperando_segundo = false;
    }

    fn limpiar(&mut self) {
        self.display = String::from("0");
        self.primer_numero = 0.0;
        self.operacion = Operacion::Ninguna;
        self.esperando_segundo = false;
        self.resultado_mostrado = false;
    }
}

impl eframe::App for Calculadora {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // ---- Display ----
            ui.vertical_centered(|ui| {
                ui.add_sized(
                    [ui.available_width(), 60.0],
                        egui::TextEdit::singleline(&mut self.display)
                            .font(egui::TextStyle::Heading)
                            .horizontal_align(egui::Align::RIGHT)
                            .frame(false),
                );
            });

            ui.add_space(10.0);

            // ---- Botones ----
            let boton_size = [60.0, 60.0];

            // Fila 1: 7 8 9 /
            ui.horizontal(|ui| {
                if ui.add_sized(boton_size, egui::Button::new("7")).clicked() {
                    self.presionar_numero('7');
                }
                if ui.add_sized(boton_size, egui::Button::new("8")).clicked() {
                    self.presionar_numero('8');
                }
                if ui.add_sized(boton_size, egui::Button::new("9")).clicked() {
                    self.presionar_numero('9');
                }
                if ui.add_sized(boton_size, egui::Button::new("/")).clicked() {
                    self.presionar_operacion(Operacion::Division);
                }
            });

            // Fila 2: 4 5 6 *
            ui.horizontal(|ui| {
                if ui.add_sized(boton_size, egui::Button::new("4")).clicked() {
                    self.presionar_numero('4');
                }
                if ui.add_sized(boton_size, egui::Button::new("5")).clicked() {
                    self.presionar_numero('5');
                }
                if ui.add_sized(boton_size, egui::Button::new("6")).clicked() {
                    self.presionar_numero('6');
                }
                if ui.add_sized(boton_size, egui::Button::new("*")).clicked() {
                    self.presionar_operacion(Operacion::Multiplicacion);
                }
            });

            // Fila 3: 1 2 3 -
            ui.horizontal(|ui| {
                if ui.add_sized(boton_size, egui::Button::new("1")).clicked() {
                    self.presionar_numero('1');
                }
                if ui.add_sized(boton_size, egui::Button::new("2")).clicked() {
                    self.presionar_numero('2');
                }
                if ui.add_sized(boton_size, egui::Button::new("3")).clicked() {
                    self.presionar_numero('3');
                }
                if ui.add_sized(boton_size, egui::Button::new("-")).clicked() {
                    self.presionar_operacion(Operacion::Resta);
                }
            });

            // Fila 4: C 0 . +
            ui.horizontal(|ui| {
                if ui.add_sized(boton_size, egui::Button::new("C")).clicked() {
                    self.limpiar();
                }
                if ui.add_sized(boton_size, egui::Button::new("0")).clicked() {
                    self.presionar_numero('0');
                }
                if ui.add_sized(boton_size, egui::Button::new(".")).clicked() {
                    self.presionar_numero('.');
                }
                if ui.add_sized(boton_size, egui::Button::new("+")).clicked() {
                    self.presionar_operacion(Operacion::Suma);
                }
            });

            // Fila 5: = (ocupa 4 columnas)
            ui.horizontal(|ui| {
                ui.add_space(180.0); // centrar el =
                if ui.add_sized([60.0, 60.0], egui::Button::new("=")).clicked() {
                    self.calcular();
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([300.0, 400.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Calculadora",
        options,
        Box::new(|_cc| Box::new(Calculadora::nuevo())),
    )
}