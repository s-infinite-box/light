
```shell
# 静态库编译
go build -buildmode=c-archive -o libhelloworld.a main.go
# 动态库编译
go build -o libhelloworld.so -buildmode=c-shared main.go
``` 

gcc -c main.c -L./libhelloworld.a -lhelloworld -o main
