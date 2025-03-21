### 编译为 hello.o
gcc -c hello.c
### 编译为 libhello.a
gcc -c hello.c -o hello.o && ar rcs libhello.a hello.o
### 编译为 main 连接静态库
gcc -c main.c -L. -lhello -o main　&& ./main　
