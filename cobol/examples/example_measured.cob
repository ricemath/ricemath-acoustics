>>SOURCE FORMAT IS FREE
*> The speed of sound with a measured temperature, and the note of a wide interval.
IDENTIFICATION DIVISION.
PROGRAM-ID. example-measured.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-constants.cpy".
COPY "ricemath-types.cpy".
COPY "ricemath-measured-data.cpy".
01  SHOWN               PIC ZZZ9.99.
01  SHOWN-KIND          PIC 9.
PROCEDURE DIVISION.
    *> The first call: 293.15 K, standard deviation 0.5 K. No note.
    MOVE 293.15 TO RM-U-VALUE(1)
    MOVE 0.5 TO RM-U-STD-DEV(1)
    PERFORM SPEED-OF-SOUND-AIR-U
    PERFORM CHECK-STATUS
    MOVE RM-U-OUT-VALUE TO SHOWN
    DISPLAY "Speed of sound: " FUNCTION TRIM(SHOWN) " m/s"
    MOVE RM-U-OUT-STD-DEV TO SHOWN
    DISPLAY "Standard deviation: " FUNCTION TRIM(SHOWN) " m/s"
    MOVE RM-U-NOTE-KIND TO SHOWN-KIND
    DISPLAY "Note kind: " SHOWN-KIND

    *> The second call: the interval of two standard deviations leaves the range.
    MOVE 200 TO RM-U-STD-DEV(1)
    PERFORM SPEED-OF-SOUND-AIR-U
    PERFORM CHECK-STATUS
    MOVE RM-U-OUT-VALUE TO SHOWN
    DISPLAY "Speed of sound: " FUNCTION TRIM(SHOWN) " m/s"
    DISPLAY "Note: " FUNCTION TRIM(RM-U-NOTE-TEXT)
        " (input " FUNCTION TRIM(RM-U-INPUT-NAME) ")"
    STOP RUN.

CHECK-STATUS.
    IF RM-U-STATUS NOT = RM-ACOUSTICS-OK
        DISPLAY "Error " RM-U-STATUS
        STOP RUN RETURNING 1
    END-IF.

COPY "ricemath-measured.cpy".
