               WHEN OTHER
                   DISPLAY "unknown row " FUNCTION TRIM(ROW-NAME)
           END-EVALUATE
           ADD 1 TO ROWS
           IF RM-U-STATUS NOT = 0 OR PLAIN-STATUS NOT = 0 OR N NOT = NG
               PERFORM FAIL-CASE
               EXIT PARAGRAPH
           END-IF
           MOVE RM-U-OUT-VALUE TO OUT-VALUE-COPY
           IF OUT-VALUE-BITS NOT = PLAIN-BITS
               PERFORM FAIL-CASE
           END-IF
           MOVE 0 TO WANT-VAR
           MOVE 1.0E-9 TO TOL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
               MOVE RM-U-GRAD(I) TO GOT
               MOVE WANT-GRAD(I) TO WANT
               PERFORM CHECK-NEAR
               COMPUTE WANT-VAR = WANT-VAR
                   + (WANT-GRAD(I) * RM-U-STD-DEV(I)) ** 2
           END-PERFORM
           MOVE RM-U-OUT-STD-DEV TO GOT
           COMPUTE WANT = FUNCTION SQRT(WANT-VAR)
           PERFORM CHECK-NEAR.

       CLEAR-INPUTS.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 12
               MOVE 0 TO RM-U-VALUE(I) RM-U-STD-DEV(I)
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 144
               MOVE 0 TO RM-U-CORR(I)
           END-PERFORM
           SET RM-U-CORR-PTR TO NULL.

       SET-AIR-DENSITY.
           PERFORM CLEAR-INPUTS
           MOVE 293.15 TO RM-U-VALUE(1)
           MOVE 101325 TO RM-U-VALUE(2)
           MOVE 0.5 TO RM-U-STD-DEV(1)
           MOVE 100 TO RM-U-STD-DEV(2).

       CHECK-COVARIANCE.
           MOVE "independent variance" TO CASE-NAME
           PERFORM SET-AIR-DENSITY
           PERFORM AIR-DENSITY-U
           IF RM-U-STATUS NOT = 0
               PERFORM FAIL-CASE
           END-IF
           COMPUTE GT = RM-U-GRAD(1) * 0.5
           COMPUTE GP = RM-U-GRAD(2) * 100
           MOVE 1.0E-12 TO TOL
           COMPUTE GOT = RM-U-OUT-STD-DEV ** 2
           COMPUTE WANT = GT ** 2 + GP ** 2
           PERFORM CHECK-NEAR
           MOVE "correlated variance" TO CASE-NAME
           MOVE 1 TO RM-U-CORR(1) RM-U-CORR(4)
           MOVE 0.5 TO RM-U-CORR(2) RM-U-CORR(3)
           SET RM-U-CORR-PTR TO ADDRESS OF RM-U-CORRELATION
           PERFORM AIR-DENSITY-U
           COMPUTE GOT = RM-U-OUT-STD-DEV ** 2
           COMPUTE WANT = GT ** 2 + GP ** 2 + 2 * 0.5 * GT * GP
           PERFORM CHECK-NEAR
           MOVE "asymmetric correlation" TO CASE-NAME
           MOVE 0 TO RM-U-CORR(3)
           PERFORM AIR-DENSITY-U
           IF FUNCTION MOD(RM-U-STATUS, 256) NOT = RM-U-BAD-CORRELATION
               PERFORM FAIL-CASE
           END-IF
           MOVE "exact input contributes zero" TO CASE-NAME
           PERFORM SET-AIR-DENSITY
           MOVE 0 TO RM-U-STD-DEV(1)
           PERFORM AIR-DENSITY-U
           MOVE RM-U-OUT-STD-DEV TO GOT
           COMPUTE WANT = FUNCTION ABS(GP)
           PERFORM CHECK-NEAR
           MOVE "all exact gives zero std_dev" TO CASE-NAME
           MOVE 0 TO RM-U-STD-DEV(2)
           PERFORM AIR-DENSITY-U
           IF RM-U-STATUS NOT = 0 OR RM-U-OUT-STD-DEV NOT = 0
               PERFORM FAIL-CASE
           END-IF.

       CHECK-INVALID.
           MOVE "negative std_dev" TO CASE-NAME
           PERFORM CLEAR-INPUTS
           MOVE 293.15 TO RM-U-VALUE(1)
           MOVE -1 TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           DIVIDE RM-U-STATUS BY 256 GIVING RM-U-NOTE-POS
               REMAINDER RM-U-NOTE-KIND
           IF RM-U-NOTE-KIND NOT = RM-U-BAD-STD-DEV OR RM-U-NOTE-POS NOT = 1
               PERFORM FAIL-CASE
           END-IF
           MOVE "infinite std_dev" TO CASE-NAME
           MOVE INF-VALUE TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           IF FUNCTION MOD(RM-U-STATUS, 256) NOT = RM-U-BAD-STD-DEV
               PERFORM FAIL-CASE
           END-IF
           MOVE "NaN std_dev" TO CASE-NAME
           MOVE NAN-VALUE TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           IF FUNCTION MOD(RM-U-STATUS, 256) NOT = RM-U-BAD-STD-DEV
               PERFORM FAIL-CASE
           END-IF
           MOVE "plain failure reason kept" TO CASE-NAME
           MOVE -1 TO RM-U-VALUE(1)
           MOVE 0.1 TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           MOVE RM-U-STATUS TO PLAIN-STATUS
           MOVE -1 TO GOT
           CALL "rm_acoustics_speed_of_sound_air" USING
               BY VALUE GOT
               BY REFERENCE PLAIN-OUT RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RM-U-STATUS
           END-CALL
           IF RM-U-STATUS NOT = PLAIN-STATUS
               OR FUNCTION MOD(RM-U-STATUS, 256) NOT = RM-ACOUSTICS-INVALID-INPUT
               PERFORM FAIL-CASE
           END-IF.

       CHECK-NOTES.
           MOVE "near_limit note" TO CASE-NAME
           PERFORM CLEAR-INPUTS
           MOVE 293.15 TO RM-U-VALUE(1)
           MOVE 200 TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           IF RM-U-STATUS NOT = 0 OR RM-U-NOTE-KIND NOT = RM-U-NOTE-NEAR-LIMIT
               OR RM-U-NOTE-TEXT NOT = "near_limit"
               OR RM-U-INPUT-NAME NOT = "temperature"
               PERFORM FAIL-CASE
           END-IF
           MOVE "no note" TO CASE-NAME
           MOVE 0.5 TO RM-U-STD-DEV(1)
           PERFORM SPEED-OF-SOUND-AIR-U
           IF RM-U-NOTE-KIND NOT = RM-U-NOTE-NONE OR RM-U-NOTE-TEXT NOT = SPACES
               PERFORM FAIL-CASE
           END-IF
           MOVE "range note" TO CASE-NAME
           PERFORM CLEAR-INPUTS
           MOVE 200 TO RM-U-VALUE(1)
           MOVE 2 TO RM-U-STD-DEV(1)
           MOVE 190 TO RM-U-VALUE(2)
           MOVE 2 TO RM-U-STD-DEV(2)
           MOVE 0.99 TO RM-U-VALUE(3)
           MOVE 0.01 TO RM-U-STD-DEV(3)
           MOVE 343 TO RM-U-VALUE(4)
           MOVE 1 TO RM-U-STD-DEV(4)
           MOVE 0.001 TO RM-U-VALUE(5)
           MOVE 0.0001 TO RM-U-STD-DEV(5)
           PERFORM EYRING-REVERBERATION-TIME-U
           IF RM-U-STATUS NOT = 0 OR RM-U-INPUT-NAME NOT = "mean_coefficient"
               OR RM-U-NOTE-KIND NOT = RM-U-NOTE-NEAR-LIMIT
               PERFORM FAIL-CASE
           END-IF
           MOVE "corner near_limit" TO CASE-NAME
           PERFORM CLEAR-INPUTS
           MOVE 1.0E-170 TO RM-U-VALUE(1)
           MOVE 1.0E-168 TO RM-U-STD-DEV(1)
           MOVE 500 TO RM-U-VALUE(2)
           MOVE 5 TO RM-U-STD-DEV(2)
           MOVE 413 TO RM-U-VALUE(3)
           MOVE 4 TO RM-U-STD-DEV(3)
           MOVE 0.5 TO RM-U-VALUE(4)
           MOVE 0.01 TO RM-U-STD-DEV(4)
           PERFORM MASS-LAW-DIFFUSE-U
           IF RM-U-STATUS NOT = 0 OR RM-U-NOTE-KIND NOT = RM-U-NOTE-NEAR-LIMIT
               PERFORM FAIL-CASE
           END-IF
           MOVE "jump reported" TO CASE-NAME
           PERFORM CLEAR-INPUTS
           COMPUTE RM-U-VALUE(1) = 413 / (FUNCTION PI * 500)
           MOVE 0.01 TO RM-U-STD-DEV(1)
           MOVE 500 TO RM-U-VALUE(2)
           MOVE 5 TO RM-U-STD-DEV(2)
           MOVE 413 TO RM-U-VALUE(3)
           MOVE 4 TO RM-U-STD-DEV(3)
           MOVE 1.0E-200 TO RM-U-VALUE(4)
           MOVE 1.0E-200 TO RM-U-STD-DEV(4)
           PERFORM MASS-LAW-DIFFUSE-U
           IF FUNCTION MOD(RM-U-STATUS, 256) NOT = RM-U-ALL-UNAVAILABLE
               PERFORM FAIL-CASE
           END-IF.

       COPY "ricemath-measured.cpy".
