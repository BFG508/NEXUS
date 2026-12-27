       *> ======================================================================
       *> INTERNAL PHYSICS COPROCESSOR (Sequential Subprogram)
       *> ======================================================================
       *> The core and the action tool include this file with COPY, so both apply
       *> exactly the same rules:
       *>   R: integrity + value,  delta-v + 50 * value
       *>   D: integrity - value,  delta-v - 25 * value
       *> Integrity stays in 0-100 and delta-v in 0-99999.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPARTAN-PHYSICS.
       *> AUTHOR: ZORIOX ULTIMATE

       DATA DIVISION.
       WORKING-STORAGE SECTION.
       *> ----------------------------------------------------------------------
       *> HIGH-SPEED MATHEMATICAL BUFFERS
       *> ----------------------------------------------------------------------
       *> COMP (Computational) stores numbers natively in binary rather than text
       *> format, drastically speeding up CPU math. 'S' permits signed negatives.
       01  WS-CALC-INTEGRITY       PIC S9(04) COMP.
       01  WS-CALC-DELTA-V         PIC S9(06) COMP.
       *> The largest product is 999 * 50, so the buffer needs five digits.
       01  WS-MULTIPLIER           PIC 9(05)  COMP.

       LINKAGE SECTION.
       *> ----------------------------------------------------------------------
       *> SHARED MEMORY MAP
       *> ----------------------------------------------------------------------
       *> Variable lengths must identically match the main program's CALL schema.
       01  LS-INTEGRITY            PIC 9(03).
       01  LS-DELTA-V              PIC 9(05).
       01  LS-ACTION-CODE          PIC X(01).
       01  LS-ACTION-VALUE         PIC 9(03).

       PROCEDURE DIVISION USING LS-INTEGRITY
                                LS-DELTA-V
                                LS-ACTION-CODE
                                LS-ACTION-VALUE.

       0000-PROCESS-PHYSICS.
           *> 1. Load incoming memory pointers into fast math buffers
           MOVE LS-INTEGRITY TO WS-CALC-INTEGRITY
           MOVE LS-DELTA-V   TO WS-CALC-DELTA-V

           *> 2. Execute operational mathematics based on tactical directive
           EVALUATE LS-ACTION-CODE
               WHEN 'R'
                   ADD LS-ACTION-VALUE TO WS-CALC-INTEGRITY
                   MULTIPLY LS-ACTION-VALUE BY 50 GIVING WS-MULTIPLIER
                   ADD WS-MULTIPLIER TO WS-CALC-DELTA-V

               WHEN 'D'
                   SUBTRACT LS-ACTION-VALUE FROM WS-CALC-INTEGRITY
                   MULTIPLY LS-ACTION-VALUE BY 25 GIVING WS-MULTIPLIER
                   SUBTRACT WS-MULTIPLIER FROM WS-CALC-DELTA-V

               WHEN OTHER
                   CONTINUE
           END-EVALUATE

           *> ------------------------------------------------------------------
           *> 3. HARDWARE SAFETY CLAMPING
           *> ------------------------------------------------------------------
           *> Enforces strict adherence to database schema limits
           IF WS-CALC-INTEGRITY > 100
               MOVE 100 TO WS-CALC-INTEGRITY
           END-IF
           IF WS-CALC-INTEGRITY < 0
               MOVE 0 TO WS-CALC-INTEGRITY
           END-IF

           IF WS-CALC-DELTA-V > 99999
               MOVE 99999 TO WS-CALC-DELTA-V
           END-IF
           IF WS-CALC-DELTA-V < 0
               MOVE 0 TO WS-CALC-DELTA-V
           END-IF

           *> 4. Overwrite shared memory pointers with sanitized data
           MOVE WS-CALC-INTEGRITY TO LS-INTEGRITY
           MOVE WS-CALC-DELTA-V   TO LS-DELTA-V

           *> 5. Safely return execution control to the main core routine
           EXIT PROGRAM.
       END PROGRAM SPARTAN-PHYSICS.
