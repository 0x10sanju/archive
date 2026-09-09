#include <stdio.h>

int main(void) {
    int x,y;

    printf("Enter the first number: ");
    scanf("%d", &x);
    printf("Enter the second number: ");
    scanf("%d", &y);

    if (x > y) {
        printf("%d is greater than %d\n", x, y);
    } else if (x < y) {
        printf("%d is greater than %d\n", y, x);
    } else {
        printf("%d and %d are equal\n", x, y);
    }
}
