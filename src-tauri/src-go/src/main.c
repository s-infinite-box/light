//
// Created by root on 25-3-17.
//
#include <stdio.h>

#include "libhelloworld.h"    //引入库函数的头文件,这样才能找到函数声明

int main() {
    char* go_rlt = HelloWorld(); //调用库函数
    printf("%s\n", go_rlt);
    return 0;
}