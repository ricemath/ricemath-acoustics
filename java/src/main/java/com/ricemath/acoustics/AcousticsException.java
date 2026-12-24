package com.ricemath.acoustics;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A rejected native call, with the complete caller-owned C error detail. */
public final class AcousticsException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories, in C ABI order. */
    public enum Kind {
        /** Successful call. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No result exists. */ NO_VALUE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown native error. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix is not valid. */ BAD_CORRELATION,
        /** Every output is unavailable. */ ALL_UNAVAILABLE
    }

    /** Error category. */ public final Kind kind;
    /** Encoded C status. */ public final int code;
    /** Valid-field bit mask (1, 2, 4, 8, 16). */ public final int set;
    /** Expected unsigned count, stored as raw long bits. */ public final long expected;
    /** Found unsigned count, stored as raw long bits. */ public final long found;
    /** Unsigned index, stored as raw long bits. */ public final long index;
    /** Expected value. */ public final double expectedValue;
    /** Found value. */ public final double foundValue;
    /** Core input field. */ public final String field;
    /** Explanation from the C library. */ public final String reason;

    AcousticsException(int status, MemorySegment detail) {
        super(kindOf(status) + ": " + detail.getString(48) + ": " + detail.getString(80));
        kind = kindOf(status);
        code = detail.get(JAVA_INT, 0);
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    /** Binding-side error with the same detail fields; no native call is involved.
     * @param kind error category
     * @param field input or output name
     * @param reason explanation
     */
    AcousticsException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        this.code = nativeCode(kind);
        this.set = 0;
        this.expected = 0;
        this.found = 0;
        this.index = 0;
        this.expectedValue = 0.0;
        this.foundValue = 0.0;
        this.field = field;
        this.reason = reason;
    }

    private static int nativeCode(Kind kind) {
        return switch (kind) {
            case BAD_STD_DEV -> 16;
            case BAD_CORRELATION -> 17;
            case ALL_UNAVAILABLE -> 18;
            default -> kind.ordinal();
        };
    }

    static Kind kindOf(int code) {
        return switch (code & 255) {
            case 0 -> Kind.OK;
            case 1 -> Kind.INVALID_INPUT;
            case 2 -> Kind.NO_VALUE;
            case 3 -> Kind.NULL_POINTER;
            case 4 -> Kind.PANIC;
            case 16 -> Kind.BAD_STD_DEV;
            case 17 -> Kind.BAD_CORRELATION;
            case 18 -> Kind.ALL_UNAVAILABLE;
            default -> Kind.UNKNOWN_ERROR;
        };
    }
}
