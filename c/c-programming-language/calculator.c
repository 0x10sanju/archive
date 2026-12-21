#include <stdio.h>

int add(int a, int b);

int main(void) {
    int a, b;

    printf("Enter the first number: ");
    scanf("%d", &a);
    printf("Enter the second number: ");
    scanf("%d", &b);

    int sum = add(a, b);

    printf("%d + %d = %d\n", a, b, sum);
}

int add(int a, int b) {
    return a + b;
}
