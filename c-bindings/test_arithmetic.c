#include <stdio.h>
#include <assert.h>
#include <math.h>
#include "arithmetic.h"

void test_evaluate(const char *expr, double expected) {
    double result;
    char *error = NULL;

    if (!evaluate(expr, &result, &error)) {
        printf("✗ %s failed: %s\n", expr, error);
        free_error(error);
        assert(0);
    }

    if (fabs(result - expected) > 1e-10) {
        printf("✗ %s: expected %f, got %f\n", expr, expected, result);
        assert(0);
    }

    printf("✓ %s = %f\n", expr, result);
}

void test_error(const char *expr) {
    double result;
    char *error = NULL;

    if (evaluate(expr, &result, &error)) {
        printf("✗ %s should have failed but returned %f\n", expr, result);
        assert(0);
    }

    printf("✓ %s correctly failed: %s\n", expr, error);
    free_error(error);
}

int main() {
    test_evaluate("1+1", 2.0);
    test_evaluate("2*3+4", 10.0);
    test_evaluate("(10-5)/2.5", 2.0);
    test_evaluate("2+3*4", 14.0);
    test_evaluate("(2+3)*4", 20.0);
    test_evaluate("5-3", 2.0);
    test_evaluate("10/2", 5.0);
    test_error("1&2");

    printf("\nAll C tests passed!\n");
    return 0;
}
