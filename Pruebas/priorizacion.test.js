import test from 'node:test';
import assert from 'node:assert/strict';
import {
    obtenerPesoDificultad,
    calcularPrioridad,
    generarRazon,
    procesarYPriorizar
} from '../back/tareas/priorizacion.js';

test('obtenerPesoDificultad - mapeo determinista por dificultad', () => {
    assert.equal(obtenerPesoDificultad('Alta'), 3.0);
    assert.equal(obtenerPesoDificultad('Media'), 2.0);
    assert.equal(obtenerPesoDificultad('Baja'), 1.0);
    assert.equal(obtenerPesoDificultad('Desconocida'), 1.0);
});

test('calcularPrioridad - tarea urgente con días bajos y dificultad alta', () => {
    const tarea = { dificultad: 'Alta', horasEstimadas: 4, diasRestantes: 1 };
    // Score esperado: (3.0 * 4) / (1 + 0.1) = 12 / 1.1 ≈ 10.91
    assert.equal(calcularPrioridad(tarea), 10.91);
});

test('calcularPrioridad - tarea holgada con días altos y dificultad baja', () => {
    const tarea = { dificultad: 'Baja', horasEstimadas: 2, diasRestantes: 5 };
    // Score esperado: (1.0 * 2) / (5 + 0.1) = 2 / 5.1 ≈ 0.39
    assert.equal(calcularPrioridad(tarea), 0.39);
});

test('calcularPrioridad - horas ausentes (asume 2 horas por defecto)', () => {
    const tareaSinHoras = { dificultad: 'Media', diasRestantes: 2 };
    const tareaCon2Horas = { dificultad: 'Media', horasEstimadas: 2, diasRestantes: 2 };
    assert.equal(calcularPrioridad(tareaSinHoras), calcularPrioridad(tareaCon2Horas));
});

test('generarRazon - clasificación URGENTE para díasRestantes <= 1', () => {
    const tarea1Dia = { diasRestantes: 1, dificultad: 'Alta', horasEstimadas: 3 };
    const tarea0Dias = { diasRestantes: 0, dificultad: 'Baja', horasEstimadas: 1 };
    assert.match(generarRazon(tarea1Dia, 8.18), /^URGENTE/);
    assert.match(generarRazon(tarea0Dias, 10.0), /^URGENTE/);
});

test('generarRazon - clasificación IMPORTANTE (score > 3.0 y días > 1) sin undefined en horas', () => {
    const tareaConHoras = { diasRestantes: 2, dificultad: 'Alta', horasEstimadas: 5 };
    const razonConHoras = generarRazon(tareaConHoras, 7.14);
    assert.match(razonConHoras, /^IMPORTANTE/);
    assert.ok(razonConHoras.includes('5 hrs estimadas'));
    assert.ok(!razonConHoras.includes('undefined'));

    const tareaSinHoras = { diasRestantes: 2, dificultad: 'Alta' };
    const razonSinHoras = generarRazon(tareaSinHoras, 4.0);
    assert.match(razonSinHoras, /^IMPORTANTE/);
    assert.ok(razonSinHoras.includes('2 hrs estimadas'));
    assert.ok(!razonSinHoras.includes('undefined'));
});

test('generarRazon - frontera entre IMPORTANTE y MODERADO', () => {
    const tarea = { diasRestantes: 2, dificultad: 'Media', horasEstimadas: 3 };
    // Exactamente en la frontera score > 3.0
    const razonSobreFrontera = generarRazon(tarea, 3.01);
    const razonEnFrontera = generarRazon(tarea, 3.0);
    const razonBajoFrontera = generarRazon(tarea, 2.99);

    assert.match(razonSobreFrontera, /^IMPORTANTE/);
    assert.match(razonEnFrontera, /^MODERADO/);
    assert.match(razonBajoFrontera, /^MODERADO/);
});

test('procesarYPriorizar - ordena descendentemente por score', () => {
    const tareas = [
        { id: '1', nombre: 'Holgada', dificultad: 'Baja', horasEstimadas: 1, diasRestantes: 5 },
        { id: '2', nombre: 'Urgente', dificultad: 'Alta', horasEstimadas: 4, diasRestantes: 1 },
        { id: '3', nombre: 'Media', dificultad: 'Media', horasEstimadas: 3, diasRestantes: 2 }
    ];

    const priorizadas = procesarYPriorizar(tareas);
    assert.equal(priorizadas.length, 3);
    assert.equal(priorizadas[0].id, '2'); // Mayor prioridad primero
    assert.ok(priorizadas[0].score >= priorizadas[1].score);
    assert.ok(priorizadas[1].score >= priorizadas[2].score);
});

test('procesarYPriorizar - maneja lista vacía sin fallar', () => {
    const resultado = procesarYPriorizar([]);
    assert.deepEqual(resultado, []);
});

test('procesarYPriorizar - no muta la lista original (inmutabilidad)', () => {
    const tareaOriginal = { id: '1', nombre: 'Tarea', dificultad: 'Media', diasRestantes: 3, horasEstimadas: 2 };
    const listaOriginal = [tareaOriginal];
    const listaCopia = [{ ...tareaOriginal }];

    const resultado = procesarYPriorizar(listaOriginal);

    assert.notEqual(resultado, listaOriginal);
    assert.deepEqual(listaOriginal, listaCopia);
    assert.equal(listaOriginal[0].score, undefined);
    assert.equal(listaOriginal[0].razon, undefined);
    assert.ok(resultado[0].score !== undefined);
    assert.ok(resultado[0].razon !== undefined);
});
