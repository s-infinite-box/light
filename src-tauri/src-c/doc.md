### 编译为 hello.o
gcc -c hello.c 
### 编译为 libhello.a
gcc -c hello.c -o hello.o && ar rcs libhello.a hello.o
