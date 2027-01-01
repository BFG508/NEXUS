       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPARTAN-ACTION-TOOL.
       *> ======================================================================
       *> Apply one directive to one asset, without the interactive terminal.
       *>
       *>   spartan_action_tool NODE-ID DIRECTIVE VALUE
       *>
       *> DIRECTIVE is R (refuel) or D (damage) and VALUE goes from 0 to 999.
       *> It prints the new record with the fixed-width format of a snapshot.
       *> Exit codes: 0 done, 1 unknown asset or database error, 2 wrong usage.
       *> ======================================================================
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT INDEXED-DB ASSIGN TO "spartan_tactical.dat"
               ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC
               RECORD KEY IS DB-NODE-ID
               FILE STATUS IS WS-DB-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD INDEXED-DB.
       01 DB-REC.
          05 DB-NODE-TYPE PIC X(10).
          05 DB-NODE-ID PIC X(10).
          05 DB-INTEGRITY PIC 9(03).
          05 DB-DELTA-V PIC 9(05).
       WORKING-STORAGE SECTION.
       01 WS-DB-STATUS PIC X(02).
       01 WS-ARGUMENTS PIC 9(04) VALUE ZERO.
       01 WS-NODE-TEXT PIC X(80) VALUE SPACES.
       01 WS-DIRECTIVE-TEXT PIC X(80) VALUE SPACES.
       01 WS-VALUE-TEXT PIC X(80) VALUE SPACES.
       01 WS-DIRECTIVE PIC X(01).
       01 WS-LENGTH PIC 9(04).
       01 WS-VALUE PIC 9(03).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-ARGUMENTS FROM ARGUMENT-NUMBER
           IF WS-ARGUMENTS NOT = 3
               PERFORM REPORT-USAGE
           END-IF
           ACCEPT WS-NODE-TEXT FROM ARGUMENT-VALUE
           ACCEPT WS-DIRECTIVE-TEXT FROM ARGUMENT-VALUE
           ACCEPT WS-VALUE-TEXT FROM ARGUMENT-VALUE

           *> The terminal also ignores the case of both words.
           MOVE FUNCTION UPPER-CASE(WS-NODE-TEXT) TO WS-NODE-TEXT
           MOVE FUNCTION UPPER-CASE(WS-DIRECTIVE-TEXT) TO WS-DIRECTIVE-TEXT
           IF WS-NODE-TEXT = SPACES OR WS-NODE-TEXT(11:) NOT = SPACES
              OR (WS-DIRECTIVE-TEXT NOT = "R" AND WS-DIRECTIVE-TEXT NOT = "D")
              OR WS-VALUE-TEXT = SPACES OR WS-VALUE-TEXT(4:) NOT = SPACES
               PERFORM REPORT-USAGE
           END-IF
           MOVE FUNCTION LENGTH(FUNCTION TRIM(WS-VALUE-TEXT TRAILING))
               TO WS-LENGTH
           IF WS-VALUE-TEXT(1:WS-LENGTH) IS NOT NUMERIC
               PERFORM REPORT-USAGE
           END-IF
           MOVE WS-VALUE-TEXT(1:WS-LENGTH) TO WS-VALUE
           MOVE WS-DIRECTIVE-TEXT(1:1) TO WS-DIRECTIVE

           OPEN I-O INDEXED-DB
           IF WS-DB-STATUS = "35"
               DISPLAY "[SPARTAN] Indexed DB missing. Run spartan_core first."
                   UPON SYSERR
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM CHECK-DB-STATUS

           MOVE WS-NODE-TEXT(1:10) TO DB-NODE-ID
           READ INDEXED-DB KEY IS DB-NODE-ID
               INVALID KEY
                   DISPLAY "[SPARTAN] Unknown asset "
                       FUNCTION TRIM(WS-NODE-TEXT) UPON SYSERR
                   CLOSE INDEXED-DB
                   MOVE 1 TO RETURN-CODE
                   STOP RUN
           END-READ
           PERFORM CHECK-DB-STATUS

           CALL "SPARTAN-PHYSICS" USING
               BY REFERENCE DB-INTEGRITY
               BY REFERENCE DB-DELTA-V
               BY CONTENT WS-DIRECTIVE
               BY CONTENT WS-VALUE
           REWRITE DB-REC INVALID KEY CONTINUE END-REWRITE
           PERFORM CHECK-DB-STATUS
           DISPLAY DB-REC
           CLOSE INDEXED-DB
           PERFORM CHECK-DB-STATUS
           STOP RUN.

       REPORT-USAGE.
           DISPLAY "usage: spartan_action_tool NODE-ID R|D VALUE(0-999)"
               UPON SYSERR
           MOVE 2 TO RETURN-CODE
           STOP RUN.

       CHECK-DB-STATUS.
           IF WS-DB-STATUS NOT = "00"
               DISPLAY "[SPARTAN] Indexed DB error, status " WS-DB-STATUS
                   UPON SYSERR
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.
       END PROGRAM SPARTAN-ACTION-TOOL.

       COPY "spartan_physics.cbl".
