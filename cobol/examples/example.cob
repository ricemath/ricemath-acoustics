      *> The sound level of two sources and the echo time of a room.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. example.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-constants.cpy".
       COPY "ricemath-types.cpy".
       01  LEVELS.
           05  LEVEL-DB        COMP-2 OCCURS 2.
       01  LEVEL-COUNT         BINARY-DOUBLE UNSIGNED VALUE 2.
       01  TOTAL-DB            COMP-2.
       01  ROOM-VOLUME         COMP-2.
       01  ABSORPTION          COMP-2.
       01  SOUND-SPEED         COMP-2.
       01  AIR-LOSS            COMP-2.
       01  ECHO-TIME           COMP-2.
       01  RESULT-CODE         BINARY-LONG SIGNED.
       01  SHOWN               PIC ZZ9.99.
       01  SHOWN-CODE          PIC ZZZ9.
       01  REASON-TEXT         PIC X(128).
       PROCEDURE DIVISION.
           MOVE 80 TO LEVEL-DB(1)
           MOVE 80 TO LEVEL-DB(2)
           CALL "rm_acoustics_db_sum" USING
               BY REFERENCE LEVELS
               BY VALUE LEVEL-COUNT
               BY REFERENCE TOTAL-DB
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE TOTAL-DB TO SHOWN
           DISPLAY "Two sources of 80 dB: " FUNCTION TRIM(SHOWN) " dB"

           MOVE 200 TO ROOM-VOLUME
           MOVE 40 TO ABSORPTION
           MOVE 343 TO SOUND-SPEED
           MOVE 0 TO AIR-LOSS
           CALL "rm_acoustics_sabine_reverberation_time" USING
               BY VALUE ROOM-VOLUME ABSORPTION SOUND-SPEED AIR-LOSS
               BY REFERENCE ECHO-TIME
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE ECHO-TIME TO SHOWN
           DISPLAY "Reverberation time: " FUNCTION TRIM(SHOWN) " s"

      *>   A room volume below zero is rejected. The program goes on.
           MOVE -1 TO ROOM-VOLUME
           CALL "rm_acoustics_sabine_reverberation_time" USING
               BY VALUE ROOM-VOLUME ABSORPTION SOUND-SPEED AIR-LOSS
               BY REFERENCE ECHO-TIME
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           MOVE RESULT-CODE TO SHOWN-CODE
           MOVE SPACES TO REASON-TEXT
           UNSTRING RM-DETAIL-REASON DELIMITED BY LOW-VALUE
               INTO REASON-TEXT
           DISPLAY "Status " FUNCTION TRIM(SHOWN-CODE) ": "
               FUNCTION TRIM(REASON-TEXT)
           STOP RUN.

       CHECK-RESULT.
           IF RESULT-CODE NOT = RM-ACOUSTICS-OK
               MOVE RESULT-CODE TO SHOWN-CODE
               DISPLAY "Error " SHOWN-CODE
               STOP RUN RETURNING 1
           END-IF.
