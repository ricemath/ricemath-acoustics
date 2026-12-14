/* Scalar MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice. */
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_acoustics.h"
typedef int32_t (*Adapter)(const double *, double *, rm_acoustics_error_detail *);
typedef struct { const char *name; const char *args; char output; Adapter wide; Adapter narrow; } Binding;
typedef struct { double *p; uint32_t *u; size_t n; } Vec;
typedef int32_t (*SliceAdapter)(const Vec *, double *, size_t, size_t *, rm_acoustics_error_detail *);
typedef struct { const char *name; const char *args; char output; SliceAdapter call; } SliceBinding;
#include "ricemath_acoustics_mex_table.h"
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:acoustics:invalid_input", "%s", reason);
    abort();
}
static void raise(int32_t status, const rm_acoustics_error_detail *detail) {
    char identifier[100];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:acoustics:%s", rm_acoustics_error_kind_name(status));
    mexErrMsgIdAndTxt(identifier, "%s: %s (status %d)", detail->field, detail->reason, (int)status);
    abort();
}
static const SliceBinding *slice_lookup(const char *name) {
    for (size_t i = 0; i < sizeof(slice_bindings) / sizeof(slice_bindings[0]); ++i) {
        if (strcmp(name, slice_bindings[i].name) == 0) { return &slice_bindings[i]; }
    }
    return NULL;
}
static const Binding *lookup(const char *name) {
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) { return &bindings[i]; }
    }
    invalid("unknown function name");
    return NULL;
}
static double element(const mxArray *arg, mwIndex index, mwSize rank, const mwSize *shape) {
    const mwSize *dims = mxGetDimensions(arg);
    mwIndex offset = 0;
    mwSize stride = 1;
    for (mwSize axis = 0; axis < rank; ++axis) {
        const mwSize dim = axis < mxGetNumberOfDimensions(arg) ? dims[axis] : 1;
        if (dim != 1) { offset += (index % shape[axis]) * stride; }
        index /= shape[axis];
        stride *= dim;
    }
    if (mxIsSingle(arg)) { return (double)((const float *)mxGetData(arg))[offset]; }
    return ((const double *)mxGetData(arg))[offset];
}
static mwSize dimension(const mxArray *arg, mwSize axis) {
    return axis < mxGetNumberOfDimensions(arg) ? mxGetDimensions(arg)[axis] : 1;
}
static mwSize *dimensions(int count, const mxArray **args, mwSize *rank, bool *single) {
    *rank = 2;
    for (int j = 0; j < count; ++j) {
        if ((!mxIsDouble(args[j]) && !mxIsSingle(args[j])) || mxIsComplex(args[j]) || mxIsSparse(args[j])) {
            invalid("inputs must be full real double or single arrays");
        }
        if (mxIsSingle(args[j])) { *single = true; }
        if (mxGetNumberOfDimensions(args[j]) > *rank) { *rank = mxGetNumberOfDimensions(args[j]); }
    }
    mwSize *shape = mxCalloc((size_t)*rank, sizeof(mwSize));
    for (mwSize axis = 0; axis < *rank; ++axis) {
        shape[axis] = 1;
        for (int j = 0; j < count; ++j) {
            const mwSize dim = dimension(args[j], axis);
            if (shape[axis] != dim && shape[axis] != 1 && dim != 1) { invalid("incompatible input shapes"); }
            if (dim != 1) { shape[axis] = dim; }
        }
    }
    return shape;
}
static mxArray *output_array(const Binding *binding, bool single, mwSize rank, const mwSize *shape,
                             mxArray **fields) {
    const int count = binding->output == 'b' ? 3 : 1;
    const char *names[] = {"lower", "centre", "upper"};
    const mxClassID type = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    for (int k = 0; k < count && k < 3; ++k) { fields[k] = mxCreateNumericArray(rank, shape, type, mxREAL); }
    if (count == 1) { return fields[0]; }
    mxArray *result = mxCreateStructMatrix(1, 1, count, names);
    for (int k = 0; k < count && k < 3; ++k) { mxSetFieldByNumber(result, 0, k, fields[k]); }
    return result;
}
static void validate(double value, char type) {
    if (type == 'd') { return; }
    const double low = type == 'u' ? 0.0 : -2147483648.0;
    const double high = type == 'u' ? 4294967295.0 : 2147483647.0;
    if (!isfinite(value) || value < low || value > high || trunc(value) != value) {
        invalid("integer argument is not representable in its C parameter type");
    }
}
static mxArray *evaluate(const Binding *binding, int count, const mxArray **args) {
    bool single = false;
    mwSize rank = 0;
    mwSize *shape = dimensions(count, args, &rank, &single);
    mxArray *fields[3] = {NULL, NULL, NULL};
    mxArray *result = output_array(binding, single, rank, shape, fields);
    const size_t length = mxGetNumberOfElements(fields[0]);
    double *values = mxCalloc((size_t)count, sizeof(double));
    for (mwIndex i = 0; (size_t)i < length; ++i) {
        for (int j = 0; j < count; ++j) {
            values[j] = element(args[j], i, rank, shape);
            validate(values[j], binding->args[j]);
        }
        double out[3] = {0.0, 0.0, 0.0};
        rm_acoustics_error_detail detail = {0};
        const int32_t status = (single ? binding->narrow : binding->wide)(values, out, &detail);
        if (status != 0) {
            raise(status, &detail);
        }
        const int count_out = binding->output == 'b' ? 3 : 1;
        for (int k = 0; k < count_out; ++k) {
            if (single) { ((float *)mxGetData(fields[k]))[i] = (float)out[k]; }
            else { ((double *)mxGetData(fields[k]))[i] = out[k]; }
        }
    }
    mxFree(values);
    mxFree(shape);
    return result;
}
static Vec slice_input(const mxArray *arg, char kind) {
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsComplex(arg) || mxIsSparse(arg)) {
        invalid("inputs must be full real double or single arrays");
    }
    const mwSize count = mxGetNumberOfElements(arg);
    const mwSize rows = mxGetM(arg);
    const mwSize cols = mxGetN(arg);
    const mwSize width = kind == 'm' ? 6 : kind == 't' ? 2 : 1;
    const bool scalar = strchr("diu", kind) != NULL;
    if (mxGetNumberOfDimensions(arg) != 2 || (scalar && count != 1)) { invalid("scalar argument must have one element"); }
    if (width > 1 ? (count != 0 && cols != width) : (rows != 1 && cols != 1 && count != 0)) {
        invalid(width > 1 ? "matrix argument has the wrong column count" : "slice argument must be a vector");
    }
    Vec vec = {mxCalloc(count + 1, sizeof(double)), mxCalloc(count + 1, sizeof(uint32_t)), count};
    for (mwSize k = 0; k < count; ++k) {
        const mwSize at = width > 1 ? (k % cols) * rows + k / cols : k;
        vec.p[k] = mxIsSingle(arg) ? (double)((const float *)mxGetData(arg))[at] : ((const double *)mxGetData(arg))[at];
        if (kind == 'o') { validate(vec.p[k], 'u'); vec.u[k] = (uint32_t)vec.p[k]; }
        else if (kind == 'i' || kind == 'u') { validate(vec.p[k], kind); }
    }
    return vec;
}
static mxArray *matrix_out(const double *values, mwSize rows, mwSize cols) {
    mxArray *out = mxCreateDoubleMatrix(rows, cols, mxREAL);
    for (mwSize k = 0; k < rows * cols; ++k) { mxGetPr(out)[(k % cols) * rows + k / cols] = values[k]; }
    return out;
}
static mxArray *evaluate_slice(const SliceBinding *binding, int count, const mxArray **args, mxArray **state) {
    Vec *vecs = mxCalloc((size_t)count + 1, sizeof(Vec));
    size_t length = 0;
    for (int j = 0; j < count; ++j) {
        vecs[j] = slice_input(args[j], binding->args[j]);
        if (binding->args[j] == 'v' && length == 0 && binding->output == 'V') { length = vecs[j].n; }
    }
    rm_acoustics_error_detail detail = {0};
    size_t written = 0;
    size_t capacity = binding->output == 'S' ? 8 : length;
    if (strcmp(binding->name, "band_filter") == 0) { capacity += 2 * (size_t)fmin(vecs[2].p[0], 1024.0); }
    double *out = mxCalloc(capacity * 6 + 1, sizeof(double));
    int32_t status = binding->call(vecs, out, capacity, &written, &detail);
    if (status != 0 && binding->output == 'S' && detail.expected > capacity && detail.expected < 1048576) {
        capacity = (size_t)detail.expected;
        out = mxCalloc(capacity * 6 + 1, sizeof(double));
        detail = (rm_acoustics_error_detail){0};
        status = binding->call(vecs, out, capacity, &written, &detail);
    }
    if (status != 0) { raise(status, &detail); }
    *state = NULL;
    if (binding->output == 'S') { return matrix_out(out, (mwSize)written, 6); }
    if (binding->output == 'V') {
        mxArray *column = mxCreateDoubleMatrix((mwSize)length, 1, mxREAL);
        if (length > 0) { memcpy(mxGetPr(column), out, length * sizeof(double)); }
        for (int j = 0; j < count; ++j) {
            if (binding->args[j] == 't') { *state = matrix_out(vecs[j].p, (mwSize)(vecs[j].n / 2), 2); }
        }
        return column;
    }
    return mxCreateDoubleScalar(out[0]);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) {
        invalid("use one function name, its inputs, and at most one output");
    }
    char *name = mxArrayToString(prhs[0]);
    mxArray *result = NULL;
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("command takes no arguments"); }
        if (strcmp(name, "version") == 0) { result = mxCreateString(rm_acoustics_version()); }
        else {
            const mwSize plain = sizeof(bindings) / sizeof(bindings[0]);
            const mwSize count = plain + sizeof(slice_bindings) / sizeof(slice_bindings[0]);
            result = mxCreateCellMatrix(count, 1);
            for (mwIndex i = 0; i < count; ++i) {
                mxSetCell(result, i, mxCreateString(i < plain ? bindings[i].name : slice_bindings[i - plain].name));
            }
        }
    } else if (slice_lookup(name) != NULL) {
        const SliceBinding *slice = slice_lookup(name);
        if ((size_t)(nrhs - 1) != strlen(slice->args)) { invalid("wrong number of arguments"); }
        mxArray *state = NULL;
        result = evaluate_slice(slice, nrhs - 1, &prhs[1], &state);
        if (nlhs == 2 && state != NULL) { plhs[1] = state; }
        else if (nlhs == 2) { invalid("only sos_filter returns a second output"); }
    } else {
        const Binding *binding = lookup(name);
        if (nlhs > 1) { invalid("use one function name, its inputs, and at most one output"); }
        if ((size_t)(nrhs - 1) != strlen(binding->args)) { invalid("wrong number of arguments"); }
        result = evaluate(binding, nrhs - 1, &prhs[1]);
    }
    mxFree(name);
    if (nlhs == 0) { mxDestroyArray(result); }
    else { plhs[0] = result; }
}
