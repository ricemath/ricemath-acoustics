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
        /** Unknown native error. */ UNKNOWN_ERROR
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

    static Kind kindOf(int code) {
        int value = code & 255;
        return value < Kind.values().length ? Kind.values()[value] : Kind.UNKNOWN_ERROR;
    }
}
