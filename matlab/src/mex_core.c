/* Scalar MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice. */
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_acoustics.h"
#include "ricemath_acoustics_uncertain.h"
typedef int32_t (*Adapter)(const double *, double *, rm_acoustics_error_detail *);
typedef struct { const char *name; const char *args; char output; Adapter wide; Adapter narrow; } Binding;
typedef struct { double *p; float *f; uint32_t *u; size_t n; } Vec;
typedef int32_t (*SliceAdapter)(const Vec *, double *, size_t, size_t *, rm_acoustics_error_detail *);
typedef int32_t (*NarrowAdapter)(const Vec *, float *, size_t, size_t *, rm_acoustics_error_detail *);
typedef struct { const char *name; const char *args; char output; SliceAdapter call; NarrowAdapter narrow; } SliceBinding;
typedef int32_t (*PropAdapter)(int32_t, const double *, const double *, rm_measured_out *, double *,
                               rm_acoustics_error_detail *);
typedef struct { const char *name; size_t count; int selector; const char *labels[8]; PropAdapter call; } PropBinding;
#include "ricemath_acoustics_mex_table.h"
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:acoustics:invalid_input", "%s", reason);
    abort();
}
static mxArray *error_detail(int32_t status, const rm_acoustics_error_detail *detail) {
    if (status == 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const char *names[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 6, names);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_acoustics_error_kind_name(status)));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t counts[] = {detail->expected, detail->found, detail->index};
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) == 0) { continue; }
        const int field = mxAddField(result, numeric[i]);
        mxArray *value = NULL;
        if (i < 3) {
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(value) = counts[i];
        } else { value = mxCreateDoubleScalar(i == 3 ? detail->expected_value : detail->found_value); }
        mxSetFieldByNumber(result, 0, field, value);
    }
    return result;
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
static mxArray *evaluate(const Binding *binding, int count, const mxArray **args, mxArray **error, bool single) {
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
            *error = error_detail(status, &detail);
            mxDestroyArray(result); mxFree(values); mxFree(shape);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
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
static size_t kind_width(char kind) {
    if (kind == 'm') { return 6; }
    if (kind == 't') { return 2; }
    return 1;
}
static void check_shape(const mxArray *arg, char kind) {
    const size_t count = mxGetNumberOfElements(arg);
    const size_t rows = mxGetM(arg);
    const size_t cols = mxGetN(arg);
    const size_t width = kind_width(kind);
    const bool scalar = strchr("diu", kind) != NULL;
    if (mxGetNumberOfDimensions(arg) != 2 || (scalar && count != 1)) {
        invalid("scalar argument must have one element");
    }
    if (width > 1 && count != 0 && cols != width) {
        invalid("matrix argument has the wrong column count");
    }
    if (width == 1 && rows != 1 && cols != 1 && count != 0) {
        invalid("slice argument must be a vector");
    }
}
static Vec slice_input(const mxArray *arg, char kind) {
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsComplex(arg) || mxIsSparse(arg)) {
        invalid("inputs must be full real double or single arrays");
    }
    check_shape(arg, kind);
    const size_t count = mxGetNumberOfElements(arg);
    const size_t rows = mxGetM(arg);
    const size_t cols = mxGetN(arg);
    const bool matrix = kind_width(kind) > 1;
    Vec vec = {mxCalloc(count + 1, sizeof(double)), mxCalloc(count + 1, sizeof(float)),
               mxCalloc(count + 1, sizeof(uint32_t)), count};
    for (size_t k = 0; k < count; ++k) {
        const size_t at = matrix ? (k % cols) * rows + k / cols : k;
        vec.p[k] = mxIsSingle(arg) ? (double)((const float *)mxGetData(arg))[at]
                                   : ((const double *)mxGetData(arg))[at];
        vec.f[k] = (float)vec.p[k];
        if (kind == 'o') { validate(vec.p[k], 'u'); vec.u[k] = (uint32_t)vec.p[k]; }
        else if (kind == 'i' || kind == 'u') { validate(vec.p[k], kind); }
    }
    return vec;
}
static mxArray *matrix_out(const double *values, size_t rows, size_t cols) {
    mxArray *out = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    for (size_t k = 0; k < rows * cols; ++k) { mxGetPr(out)[(k % cols) * rows + k / cols] = values[k]; }
    return out;
}
static void widen(Vec *vecs, int count, const float *narrow, double *out, size_t length) {
    for (size_t i = 0; i < length; ++i) { out[i] = (double)narrow[i]; }
    for (int j = 0; j < count; ++j) {
        for (size_t i = 0; i < vecs[j].n; ++i) { vecs[j].p[i] = (double)vecs[j].f[i]; }
    }
}
static size_t buffer_capacity(const mxArray *options, size_t capacity) {
    if (options == NULL) { return capacity; }
    if (!mxIsDouble(options) || mxIsComplex(options) || mxGetNumberOfElements(options) != 1) {
        invalid("invalid buffer capacity");
    }
    const double value = mxGetScalar(options);
    if (!isfinite(value) || value < 0 || value > 16777216 || trunc(value) != value) {
        invalid("invalid buffer capacity");
    }
    return (size_t)value;
}
static mxArray *slice_output(const SliceBinding *binding, const Vec *vecs, const double *out,
                              size_t capacity, size_t written, mxArray **state) {
    *state = NULL;
    if (binding->output == 'S') { return matrix_out(out, written, 6); }
    if (binding->output == 'V') {
        const size_t count = written == (size_t)-1 ? capacity : written;
        mxArray *column = mxCreateDoubleMatrix((mwSize)count, 1, mxREAL);
        if (count > 0) { memcpy(mxGetPr(column), out, count * sizeof(double)); }
        for (int j = 0; (size_t)j < strlen(binding->args); ++j) {
            if (binding->args[j] == 't') { *state = matrix_out(vecs[j].p, vecs[j].n / 2, 2); }
        }
        return column;
    }
    return mxCreateDoubleScalar(out[0]);
}
static mxArray *evaluate_slice(const SliceBinding *binding, int count, const mxArray **args, mxArray **state, mxArray **error, const mxArray *options) {
    Vec *vecs = mxCalloc((size_t)count + 1, sizeof(Vec));
    size_t length = 0;
    bool single = false;
    for (int j = 0; j < count; ++j) {
        single = single || mxIsSingle(args[j]);
        vecs[j] = slice_input(args[j], binding->args[j]);
        if (binding->args[j] == 'v' && length == 0 && binding->output == 'V') { length = vecs[j].n; }
    }
    rm_acoustics_error_detail detail = {0};
    size_t written = (size_t)-1;
    size_t capacity = binding->output == 'S' ? 8 : length;
    if (strcmp(binding->name, "k_weighting_design") == 0) { capacity = 12; }
    if (strcmp(binding->name, "band_filter") == 0) { capacity += 2 * (size_t)fmin(vecs[2].p[0], 1024.0); }
    capacity = buffer_capacity(options, capacity);
    double *out = mxCalloc(capacity * 6 + 1, sizeof(double));
    float *narrow = mxCalloc(capacity * 6 + 1, sizeof(float));
    int32_t status = single ? binding->narrow(vecs, narrow, capacity, &written, &detail) : binding->call(vecs, out, capacity, &written, &detail);
    if (status != 0 && options == NULL && binding->output == 'S' && detail.expected > capacity && detail.expected < 1048576) {
        capacity = (size_t)detail.expected;
        out = mxCalloc(capacity * 6 + 1, sizeof(double));
        detail = (rm_acoustics_error_detail){0};
        narrow = mxCalloc(capacity * 6 + 1, sizeof(float));
        status = single ? binding->narrow(vecs, narrow, capacity, &written, &detail) : binding->call(vecs, out, capacity, &written, &detail);
    }
    if (status != 0) { *error = error_detail(status, &detail); return mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (single) { widen(vecs, count, narrow, out, capacity * 6 + 1); }
    return slice_output(binding, vecs, out, capacity, written, state);
}
static bool has_nonnumeric(int count, const mxArray **args) {
    for (int j = 0; j < count; ++j) {
        if (!mxIsDouble(args[j]) && !mxIsSingle(args[j])) { return true; }
    }
    return false;
}
static double scalar_of(const mxArray *arg, const char *what) {
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsComplex(arg) || mxIsSparse(arg)
        || mxGetNumberOfElements(arg) != 1) {
        invalid(what);
    }
    return mxIsSingle(arg) ? (double)*(const float *)mxGetData(arg) : *(const double *)mxGetData(arg);
}
static double struct_field(const mxArray *arg, const char *field) {
    const mxArray *item = mxGetField(arg, 0, field);
    if (item == NULL) { invalid("a measured struct needs the fields value and std_dev"); }
    return scalar_of(item, "value and std_dev must be real scalar numbers");
}
static const PropBinding *prop_lookup(const char *name) {
    for (size_t i = 0; i < sizeof(prop_bindings) / sizeof(prop_bindings[0]); ++i) {
        if (strcmp(name, prop_bindings[i].name) == 0) { return &prop_bindings[i]; }
    }
    invalid("this function does not accept measured structs");
    return NULL;
}
static void read_measured(const mxArray *arg, double *value, double *dev) {
    if (mxIsStruct(arg)) {
        if (mxGetNumberOfElements(arg) != 1) { invalid("struct arrays are not accepted; pass one scalar struct"); }
        *value = struct_field(arg, "value");
        *dev = struct_field(arg, "std_dev");
    } else if (mxIsDouble(arg) || mxIsSingle(arg)) {
        *value = scalar_of(arg, "a measured input must be a scalar number or struct");
    } else { invalid("inputs must be numbers or scalar structs with value and std_dev"); }
}
static mxArray *measured_result(const PropBinding *binding, const rm_measured_out *out, const double *gradient,
                                size_t used) {
    const int32_t kind = out->note & 255;
    const int32_t at = out->note / 256;
    if (kind == RM_ACOUSTICS_NOTE_NEAR_LIMIT) {
        const bool named = at > 0 && (size_t)at <= binding->count;
        mexWarnMsgIdAndTxt("ricemath:acoustics:near_limit", "near_limit: %s",
                           named ? binding->labels[at - 1] : "seam");
    }
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(result, 0, "value", mxCreateDoubleScalar(out->value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(out->std_dev));
    mxArray *grad = mxCreateDoubleMatrix(1, (mwSize)used, mxREAL);
    for (size_t k = 0; k < used; ++k) { mxGetPr(grad)[k] = gradient[k]; }
    mxSetField(result, 0, "gradient", grad);
    const bool lost = kind == RM_ACOUSTICS_NOTE_UNAVAILABLE;
    mxSetField(result, 0, "unavailable", mxCreateString(lost ? rm_acoustics_note_text(out->note) : ""));
    return result;
}
static mxArray *run_measured(const char *name, int nrhs, const mxArray *prhs[], mxArray **error) {
    const PropBinding *binding = prop_lookup(name);
    if ((size_t)(nrhs - 1) != binding->count) { invalid("wrong number of arguments"); }
    double values[8] = {0.0};
    double devs[8] = {0.0};
    size_t used = 0;
    int32_t selector = 0;
    for (size_t j = 0; j < binding->count; ++j) {
        if (j == 0 && binding->selector != 0) {
            const double chosen = scalar_of(prhs[1], "the selector must be a plain number");
            validate(chosen, 'i');
            selector = (int32_t)chosen;
        } else { read_measured(prhs[j + 1], &values[used], &devs[used]); ++used; }
    }
    rm_measured_out out = {0.0, 0.0, 0};
    double gradient[8] = {0.0};
    rm_acoustics_error_detail detail = {0};
    const int32_t status = binding->call(selector, values, devs, &out, gradient, &detail);
    if (status == 0) { return measured_result(binding, &out, gradient, used); }
    *error = error_detail(status, &detail);
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}
static mxArray *run_scalar(const char *name, int nrhs, const mxArray *prhs[], mxArray **error) {
        if (has_nonnumeric(nrhs - 1, &prhs[1])) { return run_measured(name, nrhs, prhs, error); }
        const Binding *binding = lookup(name);
        bool single = false;
        if ((size_t)(nrhs - 2) == strlen(binding->args) && mxIsSingle(prhs[nrhs - 1])
            && mxGetNumberOfElements(prhs[nrhs - 1]) == 0) { single = true; --nrhs; }
        if ((size_t)(nrhs - 1) != strlen(binding->args)) { invalid("wrong number of arguments"); }
        return evaluate(binding, nrhs - 1, &prhs[1], error, single);
}
#include "mex_recording.h"
static mxArray *function_list(void) {
    const size_t plain = sizeof(bindings) / sizeof(bindings[0]);
    const size_t slices = sizeof(slice_bindings) / sizeof(slice_bindings[0]);
    const size_t count = plain + slices + sizeof(rec_bindings) / sizeof(rec_bindings[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)count, 1);
    for (size_t i = 0; i < count; ++i) {
        const char *label;
        if (i < plain) {
            label = bindings[i].name;
        } else if (i < plain + slices) {
            label = slice_bindings[i - plain].name;
        } else {
            label = rec_bindings[i - plain - slices].name;
        }
        mxSetCell(result, (mwIndex)i, mxCreateString(label));
    }
    return result;
}
static mxArray *command(const char *name, int nrhs) {
    if (nrhs != 1) { invalid("command takes no arguments"); }
    return strcmp(name, "version") == 0 ? mxCreateString(rm_acoustics_version()) : function_list();
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs < 1 || nlhs > 3 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) {
        invalid("use the public function wrappers");
    }
    char *name = mxArrayToString(prhs[0]);
    const SliceBinding *slice = slice_lookup(name);
    const RecBinding *recording = rec_lookup(name);
    mxArray *result = NULL;
    mxArray *outputs[3] = {NULL, NULL, NULL};
    mxArray **saved = plhs; plhs = outputs;
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        result = command(name, nrhs);
    } else if (recording != NULL) {
        result = run_recording(recording, nrhs, prhs, &plhs[1], &plhs[2]);
    } else if (slice != NULL) {
        const mxArray *options = NULL;
        if ((size_t)(nrhs - 2) == strlen(slice->args)) { options = prhs[--nrhs]; }
        if ((size_t)(nrhs - 1) != strlen(slice->args)) { invalid("wrong number of arguments"); }
        mxArray *state = NULL;
        result = evaluate_slice(slice, nrhs - 1, &prhs[1], &state, &plhs[1], options);
        if (state != NULL) { mxDestroyArray(plhs[2]); plhs[2] = state; }
    } else {
        result = run_scalar(name, nrhs, prhs, &plhs[1]);
    }
    mxFree(name);
    plhs[0] = result;
    for (int i = 0; i < 3; ++i) {
        if (i < nlhs) { saved[i] = plhs[i]; } else { mxDestroyArray(plhs[i]); }
    }
}
