#include <stdio.h>

void swap(int *n1, int *n2);

int main() {
    int n1 = 10;
    int n2 = 20;

    printf("Before\n");
    printf("n1 contains %i\nn2 contains %i\n", n1, n2);

    printf("After\n");
    swap(&n1, &n2);
    printf("n1 contains %i\nn2 contains %i\n", n1, n2);

}

void swap(int *n1, int *n2) {
    int tmp = *n1;
    *n1 = *n2;
    *n2 = tmp;
}