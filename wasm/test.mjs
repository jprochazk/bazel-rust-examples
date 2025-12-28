import { describe, it } from 'node:test';
import assert from 'node:assert';
import { evaluate } from './wasm/wasm.js';

describe('evaluate', () => {
    it('should eval 1+1', () => {
        assert.strictEqual(evaluate('1+1'), 2);
    });

    it('should eval 2*3+4', () => {
        assert.strictEqual(evaluate('2*3+4'), 10);
    });

    it('should eval (10-5)/2.5', () => {
        assert.strictEqual(evaluate('(10-5)/2.5'), 2);
    });

    it('should eval 2+3*4', () => {
        assert.strictEqual(evaluate('2+3*4'), 14);
    });

    it('should eval (2+3)*4', () => {
        assert.strictEqual(evaluate('(2+3)*4'), 20);
    });

    it('should eval 5-3', () => {
        assert.strictEqual(evaluate('5-3'), 2);
    });

    it('should eval 10/2', () => {
        assert.strictEqual(evaluate('10/2'), 5);
    });

    it('should error on invalid expression', () => {
        assert.throws(() => evaluate('1&2'));
    });
});

