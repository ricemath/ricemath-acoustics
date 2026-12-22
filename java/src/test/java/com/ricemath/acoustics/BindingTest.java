package com.ricemath.acoustics;

/** Plain Java contract tests; no external test framework. */
public final class BindingTest {
    private BindingTest() {}

    /** Run the contract tests. @param args unused */
    public static void main(String[] args) {
        if (Math.abs(Acoustics.dbFromPowerRatio(10.0) - 10.0) > 1e-12) {
            throw new AssertionError("power ratio");
        }
        System.out.println("Java binding contract: ok");
    }
}
