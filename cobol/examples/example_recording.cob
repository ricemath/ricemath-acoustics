      *> The calibration factor of a recording and a loudness.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. example_recording.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-constants.cpy".
       COPY "ricemath-types.cpy".
       01  SAMPLES.
           05  SAMPLE-PA       COMP-2 OCCURS 4.
       01  SAMPLE-COUNT        BINARY-DOUBLE UNSIGNED VALUE 4.
       01  KNOWN-RMS           COMP-2.
       01  FACTOR              COMP-2.
       01  POWER-IN            COMP-2.
       01  LOUDNESS            COMP-2.
       01  RESULT-CODE         BINARY-LONG SIGNED.
       01  SHOWN               PIC -9.99.
       01  SHOWN-CODE          PIC ZZZ9.
       PROCEDURE DIVISION.
           MOVE 0.5 TO SAMPLE-PA(1)
           MOVE -0.5 TO SAMPLE-PA(2)
           MOVE 0.5 TO SAMPLE-PA(3)
           MOVE -0.5 TO SAMPLE-PA(4)
           MOVE 1 TO KNOWN-RMS
           CALL "rm_acoustics_calibration_factor" USING
               BY REFERENCE SAMPLES
               BY VALUE SAMPLE-COUNT KNOWN-RMS
               BY REFERENCE FACTOR
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE FACTOR TO SHOWN
           DISPLAY "Calibration factor: " FUNCTION TRIM(SHOWN)

           MOVE 1 TO POWER-IN
           CALL "rm_acoustics_loudness_from_power" USING
               BY VALUE POWER-IN
               BY REFERENCE LOUDNESS
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE LOUDNESS TO SHOWN
           DISPLAY "Loudness: " FUNCTION TRIM(SHOWN)
           STOP RUN.

       CHECK-RESULT.
           IF RESULT-CODE NOT = RM-ACOUSTICS-OK
               MOVE RESULT-CODE TO SHOWN-CODE
               DISPLAY "Error " SHOWN-CODE
               STOP RUN RETURNING 1
           END-IF.
