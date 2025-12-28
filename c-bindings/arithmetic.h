#ifndef ARITHMETIC_H
#define ARITHMETIC_H

#include <stdbool.h>

bool evaluate(const char *input, double *result, char **error);
void free_error(char *error);

#endif
