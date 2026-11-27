// ============================================================================
// ORGANIZADOR DE TAREAS - ENGINE FUNCIONAL EN RUST
// Materia: Programación Funcional | FIME UdeC
// Estudiante: Melvin Jaeen García Camacho
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum Dificultad {
    Alta,
    Media,
    Baja,
}

#[derive(Debug, Clone)]
pub struct Tarea {
    pub nombre: String,
    pub materia: String,
    pub dias_restantes: u32,
    pub dificultad: Dificultad,
    pub horas_estimadas: Option<u32>,
}

impl Tarea {
    pub fn nueva(
        nombre: &str,
        materia: &str,
        dias_restantes: u32,
        dificultad: Dificultad,
        horas_estimadas: Option<u32>,
    ) -> Self {
        Tarea {
            nombre: nombre.to_string(),
            materia: materia.to_string(),
            dias_restantes,
            dificultad,
            horas_estimadas,
        }
    }
}

// 1. Función Pura: Obtener peso según dificultad usando Pattern Matching
pub fn obtener_peso_dificultad(dificultad: &Dificultad) -> f64 {
    match dificultad {
        Dificultad::Alta => 3.0,
        Dificultad::Media => 2.0,
        Dificultad::Baja => 1.0,
    }
}

// 2. Función Pura: Calcular el score numérico de prioridad
pub fn calcular_prioridad(tarea: &Tarea) -> f64 {
    let peso = obtener_peso_dificultad(&tarea.dificultad);
    let horas = tarea.horas_estimadas.unwrap_or(2) as f64;
    (peso * horas) / (tarea.dias_restantes as f64 + 0.1)
}

// 3. Función Pura: Generar recomendación agéntica basada en la tarea y su prioridad
pub fn generar_razon(tarea: &Tarea, score: f64) -> String {
    if tarea.dias_restantes <= 1 {
        format!(
            "URGENTE. Vence en menos de 24 horas y tiene dificultad {:?}.",
            tarea.dificultad
        )
    } else if score > 3.0 {
        format!(
            "IMPORTANTE. Requiere tiempo considerable ({:?} hrs estimadas).",
            tarea.horas_estimadas.unwrap_or(2)
        )
    } else {
        "MODERADO. Tarea corta con suficiente tiempo disponible.".to_string()
    }
}

// 4. Canalización Funcional (Pipeline): Filtrar, mapear y ordenar la lista
pub fn procesar_y_priorizar(tareas: &[Tarea]) -> Vec<(&Tarea, f64, String)> {
    let mut lista_evaluada: Vec<(&Tarea, f64, String)> = tareas
        .iter()
        .map(|t| {
            let score = calcular_prioridad(t);
            let razon = generar_razon(t, score);
            (t, score, razon)
        })
        .collect();

    lista_evaluada.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    lista_evaluada
}

// 5. Función de Alto Orden (fold): Acumula el tiempo total estimado
pub fn calcular_tiempo_total_estimado(tareas: &[Tarea]) -> u32 {
    tareas.iter().fold(0, |acc, t| acc + t.horas_estimadas.unwrap_or(2))
}

// 6. Función de Alto Orden (filter): Extrae un subconjunto inmutable por nivel de dificultad
pub fn filtrar_por_dificultad<'a>(tareas: &'a [Tarea], dificultad: Dificultad) -> Vec<&'a Tarea> {
    tareas.iter().filter(|t| t.dificultad == dificultad).collect()
}

fn main() {
    println!("========================================================");
    println!("   ORGANIZADOR DE TAREAS - ENGINE FUNCIONAL EN RUST");
    println!("========================================================\n");

    let tareas = vec![
        Tarea::nueva("Investigación", "Física", 5, Dificultad::Baja, Some(2)),
        Tarea::nueva("Examen", "POO", 1, Dificultad::Alta, Some(4)),
        Tarea::nueva("Proyecto", "Programación Funcional", 3, Dificultad::Media, Some(6)),
    ];

    let agenda_priorizada = procesar_y_priorizar(&tareas);
    let tiempo_total = calcular_tiempo_total_estimado(&tareas);

    println!("=== AGENDA RECOMENDADA POR EL SISTEMA ===\n");
    for (pos, (tarea, _score, razon)) in agenda_priorizada.iter().enumerate() {
        println!(
            "[Prioridad {}] {} - {} (Vence en {} día(s) | Dificultad: {:?})",
            pos + 1,
            tarea.nombre,
            tarea.materia,
            tarea.dias_restantes,
            tarea.dificultad
        );
        println!("   └─ Razón: {}\n", razon);
    }
    println!("Tiempo total estimado (fold): {} horas", tiempo_total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peso_alta() {
        assert_eq!(obtener_peso_dificultad(&Dificultad::Alta), 3.0);
    }

    #[test]
    fn test_peso_media() {
        assert_eq!(obtener_peso_dificultad(&Dificultad::Media), 2.0);
    }

    #[test]
    fn test_peso_baja() {
        assert_eq!(obtener_peso_dificultad(&Dificultad::Baja), 1.0);
    }

    #[test]
    fn test_prioridad_tarea_urgente_alta() {
        let tarea = Tarea::nueva("Examen", "POO", 1, Dificultad::Alta, Some(4));
        let score = calcular_prioridad(&tarea);
        assert!(score > 10.0, "Esperaba score > 10, obtuvo: {}", score);
    }

    #[test]
    fn test_prioridad_tarea_con_dias_holgados() {
        let tarea = Tarea::nueva("Investigación", "Física", 5, Dificultad::Baja, Some(2));
        let score = calcular_prioridad(&tarea);
        assert!(score < 1.0, "Esperaba score < 1.0, obtuvo: {}", score);
    }

    #[test]
    fn test_prioridad_con_horas_none_usa_default() {
        let tarea_sin_horas = Tarea::nueva("Tarea sin horas", "Álgebra", 3, Dificultad::Media, None);
        let tarea_con_dos = Tarea::nueva("Tarea con 2hrs", "Álgebra", 3, Dificultad::Media, Some(2));
        let score_none = calcular_prioridad(&tarea_sin_horas);
        let score_dos = calcular_prioridad(&tarea_con_dos);
        assert!(
            (score_none - score_dos).abs() < 1e-9,
            "None y Some(2) deben dar el mismo score. Got {} vs {}",
            score_none, score_dos
        );
    }

    #[test]
    fn test_razon_urgente_cuando_vence_hoy() {
        let tarea = Tarea::nueva("Entrega", "Cálculo", 0, Dificultad::Alta, Some(3));
        let razon = generar_razon(&tarea, calcular_prioridad(&tarea));
        assert!(razon.contains("URGENTE"));
    }

    #[test]
    fn test_razon_importante_cuando_score_alto() {
        let tarea = Tarea::nueva("Proyecto", "POO", 2, Dificultad::Alta, Some(5));
        let score = calcular_prioridad(&tarea);
        let razon = generar_razon(&tarea, score);
        assert!(razon.contains("IMPORTANTE"));
    }

    #[test]
    fn test_razon_moderado_cuando_score_bajo() {
        let tarea = Tarea::nueva("Lectura", "Historia", 10, Dificultad::Baja, Some(1));
        let score = calcular_prioridad(&tarea);
        let razon = generar_razon(&tarea, score);
        assert!(razon.contains("MODERADO"));
    }

    #[test]
    fn test_pipeline_ordena_correctamente() {
        let tareas = vec![
            Tarea::nueva("Investigación", "Física", 5, Dificultad::Baja, Some(2)),
            Tarea::nueva("Examen", "POO", 1, Dificultad::Alta, Some(4)),
            Tarea::nueva("Proyecto", "Programación Funcional", 3, Dificultad::Media, Some(6)),
        ];
        let agenda = procesar_y_priorizar(&tareas);
        assert_eq!(agenda[0].0.nombre, "Examen");
    }

    #[test]
    fn test_pipeline_devuelve_todos_los_elementos() {
        let tareas = vec![
            Tarea::nueva("A", "Mat", 3, Dificultad::Baja, Some(1)),
            Tarea::nueva("B", "Mat", 2, Dificultad::Media, Some(2)),
            Tarea::nueva("C", "Mat", 1, Dificultad::Alta, Some(3)),
        ];
        let agenda = procesar_y_priorizar(&tareas);
        assert_eq!(agenda.len(), 3);
    }

    #[test]
    fn test_pipeline_con_lista_vacia_no_falla() {
        let tareas: Vec<Tarea> = vec![];
        let agenda = procesar_y_priorizar(&tareas);
        assert!(agenda.is_empty());
    }

    // GRUPO 5: calcular_tiempo_total_estimado (fold)
    #[test]
    fn test_calcular_tiempo_total_estimado_suma_correcta() {
        let tareas = vec![
            Tarea::nueva("A", "Mat", 1, Dificultad::Baja, Some(2)),
            Tarea::nueva("B", "Mat", 1, Dificultad::Media, Some(4)),
            Tarea::nueva("C", "Mat", 1, Dificultad::Alta, Some(6)),
            Tarea::nueva("D", "Mat", 1, Dificultad::Alta, Some(3)),
        ];
        assert_eq!(calcular_tiempo_total_estimado(&tareas), 15);
    }

    #[test]
    fn test_calcular_tiempo_total_estimado_con_none() {
        let tareas = vec![
            Tarea::nueva("A", "Mat", 1, Dificultad::Baja, None), // default 2
            Tarea::nueva("B", "Mat", 1, Dificultad::Media, Some(5)),
        ];
        assert_eq!(calcular_tiempo_total_estimado(&tareas), 7);
    }

    #[test]
    fn test_calcular_tiempo_total_estimado_lista_vacia() {
        let tareas: Vec<Tarea> = vec![];
        assert_eq!(calcular_tiempo_total_estimado(&tareas), 0);
    }

    // GRUPO 6: filtrar_por_dificultad (filter)
    #[test]
    fn test_filtrar_por_dificultad_altas() {
        let tareas = vec![
            Tarea::nueva("A", "Mat", 1, Dificultad::Alta, Some(2)),
            Tarea::nueva("B", "Mat", 1, Dificultad::Media, Some(4)),
            Tarea::nueva("C", "Mat", 1, Dificultad::Alta, Some(6)),
            Tarea::nueva("D", "Mat", 1, Dificultad::Baja, Some(3)),
        ];
        let altas = filtrar_por_dificultad(&tareas, Dificultad::Alta);
        assert_eq!(altas.len(), 2);
        assert!(altas.iter().all(|t| t.dificultad == Dificultad::Alta));
    }

    #[test]
    fn test_filtrar_por_dificultad_sin_coincidencias() {
        let tareas = vec![
            Tarea::nueva("A", "Mat", 1, Dificultad::Baja, Some(2)),
            Tarea::nueva("B", "Mat", 1, Dificultad::Media, Some(4)),
        ];
        let altas = filtrar_por_dificultad(&tareas, Dificultad::Alta);
        assert!(altas.is_empty());
    }
}
