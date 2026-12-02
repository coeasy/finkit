#include <stddef.h>

#if defined(__x86_64__) && defined(__GNUC__)
#include <dlfcn.h>
#include <immintrin.h>
#include <pthread.h>

typedef __m256d (*vector_unary_fn)(__m256d);

static void *vector_math_library;
static vector_unary_fn vector_functions[12];
static pthread_once_t vector_math_once = PTHREAD_ONCE_INIT;

static void initialize_vector_math(void) {
    vector_math_library = dlopen("libmvec.so.1", RTLD_NOW | RTLD_LOCAL);
    if (vector_math_library == NULL) return;
    vector_functions[0] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_acos");
    vector_functions[1] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_asin");
    vector_functions[2] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_atan");
    vector_functions[3] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_cos");
    vector_functions[4] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_cosh");
    vector_functions[5] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_exp");
    vector_functions[6] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_log");
    vector_functions[7] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_log10");
    vector_functions[8] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_sin");
    vector_functions[9] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_sinh");
    vector_functions[10] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_tan");
    vector_functions[11] = (vector_unary_fn)dlsym(vector_math_library, "_ZGVdN4v_tanh");
}

static vector_unary_fn select_function(unsigned operation) {
    if (operation >= 12) return NULL;
    (void)pthread_once(&vector_math_once, initialize_vector_math);
    return vector_functions[operation];
}

int finkit_glibc_vector_math_available(unsigned operation) {
    return select_function(operation) != NULL;
}

void finkit_glibc_vector_math_map(const double *input, double *output,
                                 size_t length, unsigned operation) {
    vector_unary_fn function = select_function(operation);
    if (function == NULL) return;

    const __m256d sign_mask = _mm256_set1_pd(-0.0);
    const __m256d zero = _mm256_setzero_pd();
    const __m256d one = _mm256_set1_pd(1.0);
    const __m256d negative_one = _mm256_set1_pd(-1.0);
    const __m256d tanh_saturation = _mm256_set1_pd(20.0);
    size_t index = 0;
    for (; index + 4 <= length; index += 4) {
        __m256d value = _mm256_loadu_pd(input + index);
        __m256d result;
        if (operation == 11) {
            __m256d magnitude = _mm256_andnot_pd(sign_mask, value);
            __m256d saturated = _mm256_cmp_pd(magnitude, tanh_saturation, _CMP_GE_OQ);
            if (_mm256_movemask_pd(saturated) == 0x0f) {
                __m256d negative = _mm256_cmp_pd(value, zero, _CMP_LT_OQ);
                result = _mm256_blendv_pd(one, negative_one, negative);
            } else {
                result = function(value);
            }
        } else {
            result = function(value);
        }
        _mm256_storeu_pd(output + index, result);
    }
    for (; index < length; ++index) {
        double value = input[index];
        switch (operation) {
        case 0: output[index] = __builtin_acos(value); break;
        case 1: output[index] = __builtin_asin(value); break;
        case 2: output[index] = __builtin_atan(value); break;
        case 3: output[index] = __builtin_cos(value); break;
        case 4: output[index] = __builtin_cosh(value); break;
        case 5: output[index] = __builtin_exp(value); break;
        case 6: output[index] = __builtin_log(value); break;
        case 7: output[index] = __builtin_log10(value); break;
        case 8: output[index] = __builtin_sin(value); break;
        case 9: output[index] = __builtin_sinh(value); break;
        case 10: output[index] = __builtin_tan(value); break;
        case 11: output[index] = __builtin_tanh(value); break;
        }
    }
}
#else
int finkit_glibc_vector_math_available(unsigned operation) {
    (void)operation;
    return 0;
}

void finkit_glibc_vector_math_map(const double *input, double *output,
                                 size_t length, unsigned operation) {
    (void)input; (void)output; (void)length; (void)operation;
}
#endif
