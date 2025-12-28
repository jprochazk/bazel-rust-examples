import { test } from 'node:test';
import assert from 'node:assert';
import { evaluate } from './pkg/wasm.js';

test('1+1', () => {
    assert.strictEqual(evaluate('1+1'), 2);
});

test('2*3+4', () => {
    assert.strictEqual(evaluate('2*3+4'), 10);
});

test('(10-5)/2.5', () => {
    assert.strictEqual(evaluate('(10-5)/2.5'), 2);
});

test('2+3*4', () => {
    assert.strictEqual(evaluate('2+3*4'), 14);
});

test('(2+3)*4', () => {
    assert.strictEqual(evaluate('(2+3)*4'), 20);
});

test('5-3', () => {
    assert.strictEqual(evaluate('5-3'), 2);
});

test('10/2', () => {
    assert.strictEqual(evaluate('10/2'), 5);
});

test('invalid expression throws error', () => {
    assert.throws(() => evaluate('1&2'));
});
