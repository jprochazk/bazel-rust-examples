PKG_NAME = c-bindings
LIB_NAME = c_bindings
TARGET_DIR = ../target/release
LIB_PATH = $(TARGET_DIR)/lib$(LIB_NAME).so

CFLAGS = -I. -Wall -Wextra
LDFLAGS = -L$(TARGET_DIR) -l$(LIB_NAME) -lm

.PHONY: all build test clean

all: build test

build:
	cd .. && cargo build --release -p $(PKG_NAME)

test: build test_arithmetic
	LD_LIBRARY_PATH=$(TARGET_DIR) ./test_arithmetic

test_arithmetic: test_arithmetic.c arithmetic.h $(LIB_PATH)
	$(CC) $(CFLAGS) test_arithmetic.c -o test_arithmetic $(LDFLAGS)

clean:
	rm -f test_arithmetic
