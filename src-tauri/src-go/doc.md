
```shell
# 静态库编译
go build -buildmode=c-archive -o libhelloworld.a main.go
# 动态库编译
go build -o libhellowrold.so -buildmode=c-shared main.go
``` 