      *> Structs of ricemath_acoustics.h.
      *> Use: COPY "ricemath-types.cpy". in WORKING-STORAGE.
      *> rm_acoustics_band
       01  RM-ACOUSTICS-BAND.
           05  RM-BAND-LOWER            COMP-2.
           05  RM-BAND-CENTRE           COMP-2.
           05  RM-BAND-UPPER            COMP-2.
      *> rm_acoustics_band_f32
       01  RM-ACOUSTICS-BAND-F32.
           05  RM-BAND-F32-LOWER        COMP-1.
           05  RM-BAND-F32-CENTRE       COMP-1.
           05  RM-BAND-F32-UPPER        COMP-1.
      *> rm_acoustics_error_detail (208 bytes)
       01  RM-ACOUSTICS-ERROR-DETAIL.
           05  RM-DETAIL-CODE           BINARY-LONG SIGNED.
           05  RM-DETAIL-SET            BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED       BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND          BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX          BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VALUE COMP-2.
           05  RM-DETAIL-FOUND-VALUE    COMP-2.
      *>   C texts: they end at the first LOW-VALUE byte.
           05  RM-DETAIL-FIELD          PIC X(32).
           05  RM-DETAIL-REASON         PIC X(128).
