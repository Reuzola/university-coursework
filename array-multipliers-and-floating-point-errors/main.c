// CSE 323 - Computer Organization - Assignment 2, Question 2
// Ali Ozuer - 20240702046

// Part (a): read two numbers, show how they are stored as 32-bit floats
//           (hex and binary) and explain why one is exact and one is not.
// Part (b): show that A+B in floating point is not always correct.

// Compile (Linux / WSL): gcc -Wall -o q2 main.c
// Run:                   ./q2

#include <ieee754.h> // union ieee754_float (glibc, given in the assignment)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Small helper functions.

// Prints the 32 bits of a float as: sign exponent mantissa.
void print_float_binary(float f) {
    union ieee754_float u;
    u.f = f;

    printf("%u ", (unsigned)u.ieee.negative);
    for (int i = 7; i >= 0; i--) { // 8 exponent bits
        printf("%u", (u.ieee.exponent >> i) & 1U);
    }
    printf(" ");
    for (int i = 22; i >= 0; i--) { // 23 mantissa bits
        printf("%u", (u.ieee.mantissa >> i) & 1U);
    }
}

// Prints the exact value that is stored in the float (no rounding by printf).
void print_exact_value(float f) {
    char buf[128];

    // A float has at most ~150 decimal digits, %.60f is enough for normal numbers.
    snprintf(buf, sizeof(buf), "%.60f", (double)f);
    int len = (int)strlen(buf);
    while (len > 0 && buf[len - 1] == '0') { // Remove extra zeros
        buf[--len] = '\0';
    }
    if (len > 0 && buf[len - 1] == '.') buf[--len] = '\0';
    printf("%s", buf);
}

unsigned long long gcd(unsigned long long a, unsigned long long b) {
    while (b != 0) {
        const unsigned long long t = a % b;
        a = b;
        b = t;
    }
    return a;
}

// Writes the real binary value of the decimal number the user typed
// (with integer arithmetic, so it is not affected by float rounding).
// The fraction part is num/den with den = 10^digits.
//   - If den (after simplifying) is a power of 2 -> the binary fraction ends.
//   - Otherwise it repeats forever (like 1/3 = 0.333... in decimal).
// Returns 1 if the binary fraction ends, 0 if it repeats.
int print_true_binary(const char* text) {
    unsigned long long ipart = 0;
    unsigned long long num = 0;
    unsigned long long den = 1;
    int frac_digits = 0;
    const char* p = text;

    if (*p == '-' || *p == '+') p++;
    while (*p >= '0' && *p <= '9') {
        ipart = ipart * 10 + (unsigned long long)(*p++ - '0');
    }
    if (*p == '.') {
        p++;
        while (*p >= '0' && *p <= '9' && frac_digits < 9) { // Up to 9 digits
            num = num * 10 + (unsigned long long)(*p++ - '0');
            den *= 10;
            frac_digits++;
        }
    }

    // Integer part in binary.
    printf("%s", (text[0] == '-') ? "-" : "");
    if (ipart == 0) {
        printf("0");
    } else {
        int started = 0;
        for (int i = 63; i >= 0; i--) {
            const int bit = (int)((ipart >> i) & 1ULL);
            if (bit) started = 1;
            if (started) printf("%d", bit);
        }
    }

    // Simplify num/den.
    unsigned long long g = gcd(num, den);
    if (g == 0) g = 1;
    num /= g;
    den /= g;
    if (num == 0) den = 1;

    // How many factors of 2 are in den -> bits before the repeating part.
    unsigned long long d2 = den;
    int pre = 0;
    while (d2 % 2 == 0) {
        d2 /= 2;
        pre++;
    }
    const int ends = (d2 == 1);

    // Length of the repeating part = smallest k with 2^k = 1 (mod d2).
    int period = 0;
    if (!ends) {
        unsigned long long x = 2 % d2;
        period = 1;
        while (x != 1 && period < 10000000) {
            x = (x * 2) % d2;
            period++;
        }
    }

    // Fraction part: long division by 2 (multiply remainder by 2 each step).
    printf(".");
    unsigned long long rem = num;
    for (int i = 0; i < 40; i++) {
        rem *= 2;
        printf("%d", rem >= den ? 1 : 0);
        if (rem >= den) rem -= den;
        if (rem == 0) break; // The fraction ended
    }
    if (rem != 0) printf("...");
    printf("\n");

    if (ends) {
        printf("                    -> the binary fraction ends after %d bit(s)\n", pre);
    } else {
        printf("                    -> never ends: after %d bit(s) a %d-bit block repeats", pre, period);
        if (period <= 24) { // Show the repeating block if short
            rem = num;
            for (int i = 0; i < pre; i++) {
                rem *= 2;
                if (rem >= den) rem -= den;
            }
            printf(": ");
            for (int i = 0; i < period; i++) {
                rem *= 2;
                printf("%d", rem >= den ? 1 : 0);
                if (rem >= den) rem -= den;
            }
        }
        printf("\n");
    }
    return ends;
}

// Part (a)

// Shows everything about one number the user typed.
void show_number(const char* text) {
    union ieee754_float u;
    const float f = strtof(text, NULL);  // The value the computer stores (float)
    const double d = strtod(text, NULL); // Much more precise copy, used to compare
    unsigned int bits;                   // The same 32 bits seen as an integer

    u.f = f;
    memcpy(&bits, &f, sizeof(bits));

    printf("\n  You typed       : %s\n", text);
    printf("  True binary     : ");
    const int ends = print_true_binary(text);
    printf("  Stored as float : ");
    print_exact_value(f);
    printf("\n");
    printf("  Hex = binary    : 0x%08X = ", bits);
    print_float_binary(f);
    printf("\n");
    printf(
        "  Fields          : sign = %x, exponent = %x (%u - 127 = %d), mantissa = %x\n",
        (unsigned)u.ieee.negative,
        (unsigned)u.ieee.exponent,
        (unsigned)u.ieee.exponent,
        (int)u.ieee.exponent - 127,
        (unsigned)u.ieee.mantissa);

    // (double)f == d -> the float keeps the number exactly.
    if ((double)f == d && ends)
        printf("  RESULT          : EXACT (finite binary value, fits in 1 hidden + 23 mantissa bits)\n");
    else if (!ends)
        printf("  RESULT          : NOT EXACT (fraction never ends, rounded to 23 mantissa bits), error = %.3e\n", (double)f - d);
    else
        printf("  RESULT          : NOT EXACT (needs more than 24 significant bits), error = %.3e\n", (double)f - d);
}

void part_a(void) {
    char n1[64];
    char n2[64];

    printf("\n===== PART (a): exact and not exact numbers =====\n");
    printf("Enter the first number : ");
    if (scanf("%63s", n1) != 1) return;
    printf("Enter the second number: ");
    if (scanf("%63s", n2) != 1) return;

    show_number(n1);
    show_number(n2);
}

// Part (b)

// 1 if the decimal fraction part of text ends in binary (den is a power of 2).
int binary_fraction_ends(const char* text) {
    unsigned long long num = 0;
    unsigned long long den = 1;
    const char* p = strchr(text, '.');
    int digits = 0;

    if (p == NULL) return 1; // No fraction part
    for (p++; *p >= '0' && *p <= '9' && digits < 9; p++, digits++) {
        num = num * 10 + (unsigned long long)(*p - '0');
        den *= 10;
    }
    const unsigned long long g = gcd(num, den);
    if (num == 0) return 1;
    den /= g;
    while (den % 2 == 0) {
        den /= 2;
    }
    return den == 1;
}

// Writes f as m * 2^e where m is an odd integer (f > 0).
void split_float(float f, unsigned long long* m, int* e) {
    union ieee754_float u;
    u.f = f;

    *m = u.ieee.mantissa | (1U << 23); // Put the hidden 1 back
    *e = (int)u.ieee.exponent - 127 - 23;
    while ((*m & 1) == 0) { // Remove zeros at the end
        *m >>= 1;
        (*e)++;
    }
}

// Writes v in binary into out, with 'frac' bits after the binary point.
void to_binary_string(unsigned __int128 v, int frac, char* out) {
    char tmp[256];
    int n = 0;
    int k = 0;

    do { // LSB first
        tmp[n++] = (char)('0' + (int)(v & 1));
        v >>= 1;
    } while (v != 0 || n <= frac);
    for (int i = n - 1; i >= 0; i--) { // Reverse, add the point
        out[k++] = tmp[i];
        if (i == frac && frac > 0) out[k++] = '.';
    }
    out[k] = '\0';
}

// Prints a double without extra zeros at the end.
void print_double(double x) {
    char buf[128];

    snprintf(buf, sizeof(buf), "%.40f", x);
    int len = (int)strlen(buf);
    while (len > 0 && buf[len - 1] == '0') {
        buf[--len] = '\0';
    }
    if (len > 0 && buf[len - 1] == '.') buf[--len] = '\0';
    printf("%s", buf);
}

void part_b(void) {
    char ta[64];
    char tb[64];

    printf("\n===== PART (b): A + B in 32-bit float =====\n");
    printf("Enter A: ");
    if (scanf("%63s", ta) != 1) return;
    printf("Enter B: ");
    if (scanf("%63s", tb) != 1) return;

    const float a = strtof(ta, NULL);
    const float b = strtof(tb, NULL);
    if (a <= 0 || b <= 0) {
        printf("Please use positive numbers for this demo.\n");
        return;
    }
    union ieee754_float ua;
    union ieee754_float ub;
    ua.f = a;
    ub.f = b;

    // The assignment says A and B must be exact in binary, so check it.
    printf(
        "\n  A = %-12s exact in float: %-3s  exponent = %d\n",
        ta,
        (binary_fraction_ends(ta) && (double)a == strtod(ta, NULL)) ? "yes" : "NO",
        (int)ua.ieee.exponent - 127);
    printf(
        "  B = %-12s exact in float: %-3s  exponent = %d\n",
        tb,
        (binary_fraction_ends(tb) && (double)b == strtod(tb, NULL)) ? "yes" : "NO",
        (int)ub.ieee.exponent - 127);

    // This is the addition we want to test.
    const float fsum = a + b;

    // Alignment: the mantissa of the smaller number is shifted right.
    int shift = (int)ua.ieee.exponent - (int)ub.ieee.exponent;
    if (shift < 0) shift = -shift;
    printf("  Alignment: the mantissa of the smaller number is shifted %d place(s) right\n", shift);

    // Exact sum with integers (no rounding at all).
    // A = ma*2^ea, B = mb*2^eb. Put both on the same last bit (2^low).
    unsigned long long ma;
    unsigned long long mb;
    int ea;
    int eb;
    split_float(a, &ma, &ea);
    split_float(b, &mb, &eb);
    int low = ea < eb ? ea : eb;
    if (low > 0) low = 0;
    const int frac = -low; // Bits after the point
    const unsigned __int128 ia = (unsigned __int128)ma << (ea - low);
    const unsigned __int128 ib = (unsigned __int128)mb << (eb - low);
    const unsigned __int128 isum = ia + ib;
    const double exact = (double)a + (double)b; // Exact for these sizes

    char sa[256];
    char sb[256];
    char ss[256];
    to_binary_string(ia, frac, sa);
    to_binary_string(ib, frac, sb);
    to_binary_string(isum, frac, ss);
    printf("  Exact aligned addition in binary (done with integers):\n");
    printf("        A = %*s\n", (int)strlen(ss), sa);
    printf("        B = %*s\n", (int)strlen(ss), sb);
    printf("    A + B = %s\n", ss);

    // A float keeps only 24 significant bits: mark where it cuts.
    int sig = 0; // Significant bits of the sum
    for (int i = 0; ss[i] != '\0'; i++) {
        if (ss[i] == '1' || (sig > 0 && ss[i] == '0')) sig++;
    }

    int lost_nonzero = 0;
    if (sig > 24) {
        char mark[260];
        int count = 0;
        int k = 0;
        for (int i = 0; ss[i] != '\0'; i++) {
            if (ss[i] == '1' || (count > 0 && ss[i] == '0')) count++;
            mark[k++] = ss[i];
            if (count == 24 && ss[i] != '.') { // Right after the 24th bit
                mark[k++] = '|';
                count++; // Do not mark again
            } else if (count > 25 && ss[i] == '1') {
                lost_nonzero = 1; // A 1 after the cut is lost
            }
        }
        mark[k] = '\0';
        printf("      cut = %s  <- %d bits, float keeps 24\n", mark, sig);
    } else {
        printf("  The sum has only %d significant bits, so it fits in 24 bits.\n", sig);
    }

    // Results.
    unsigned int bits;
    memcpy(&bits, &fsum, sizeof(bits));
    printf("  float result   A + B = ");
    print_double((double)fsum);
    printf("   (0x%08X)\n", bits);
    printf("  correct result A + B = ");
    print_double(exact);
    printf("\n");

    if ((double)fsum == exact && !lost_nonzero) {
        printf("  RESULT: CORRECT (all bits of the sum fit in the 24-bit mantissa)\n");
    } else {
        printf("  RESULT: NOT CORRECT, error = ");
        print_double((double)fsum - exact);
        if (shift > 0)
            printf(" (low bits of the small number were shifted out)\n");
        else
            printf(" (no shift, but the sum got 1 bit longer: carry out)\n");
    }
}

int main(void) {
    while (1) {
        int choice;
        printf("\n1) Part (a)   2) Part (b)   0) Exit\nChoice: ");
        if (scanf("%d", &choice) != 1 || choice == 0) break;
        if (choice == 1)
            part_a();
        else if (choice == 2)
            part_b();
    }
    return 0;
}