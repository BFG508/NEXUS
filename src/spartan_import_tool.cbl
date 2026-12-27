       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPARTAN-IMPORT-TOOL.
       *> ======================================================================
       *> Apply the queue in spartan_import.txt to the indexed database.
       *>
       *> The queue is checked in full before the first write. If a record is
       *> invalid, or a write fails, the exit code is 1 and the queue stays as
       *> it was. Each record holds a complete asset state, so it is safe to
       *> run the same queue again after an error.
       *> ======================================================================
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT IMPORT-FILE ASSIGN TO "spartan_import.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-IMPORT-STATUS.
           SELECT INDEXED-DB ASSIGN TO "spartan_tactical.dat"
               ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC
               RECORD KEY IS DB-NODE-ID
               FILE STATUS IS WS-DB-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD IMPORT-FILE.
       01 IMPORT-REC.
          05 IN-NODE-TYPE PIC X(10).
          05 IN-NODE-ID PIC X(10).
          05 IN-INTEGRITY PIC 9(03).
          05 IN-DELTA-V PIC 9(05).
          *> Anything here means that the line has more than 28 characters.
          05 IN-EXCESS PIC X(52).
       FD INDEXED-DB.
       01 DB-REC.
          05 DB-NODE-TYPE PIC X(10).
          05 DB-NODE-ID PIC X(10).
          05 DB-INTEGRITY PIC 9(03).
          05 DB-DELTA-V PIC 9(05).
       WORKING-STORAGE SECTION.
       01 WS-IMPORT-STATUS PIC X(02).
       01 WS-DB-STATUS PIC X(02).
       01 WS-EOF PIC X VALUE 'N'.
          88 END-OF-IMPORT VALUE 'Y'.
          88 MORE-IMPORTS VALUE 'N'.
       01 WS-LINE PIC 9(06) VALUE ZERO.
       01 WS-ERRORS PIC 9(06) VALUE ZERO.
       01 WS-COUNT PIC 9(06) VALUE ZERO.
       PROCEDURE DIVISION.
       MAIN.
           OPEN INPUT IMPORT-FILE
           IF WS-IMPORT-STATUS = "35"
               DISPLAY "[SPARTAN] No import queue available."
               STOP RUN
           END-IF
           PERFORM CHECK-QUEUE-STATUS
           OPEN I-O INDEXED-DB
           IF WS-DB-STATUS = "35"
               DISPLAY "[SPARTAN] Indexed DB missing. Run spartan_core first."
               CLOSE IMPORT-FILE
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM CHECK-DB-STATUS

           PERFORM READ-QUEUE
           PERFORM UNTIL END-OF-IMPORT
               PERFORM VALIDATE-RECORD
               PERFORM READ-QUEUE
           END-PERFORM
           CLOSE IMPORT-FILE
           IF WS-ERRORS > 0
               CLOSE INDEXED-DB
               DISPLAY "[SPARTAN] Nothing imported. Invalid records: " WS-ERRORS
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF

           SET MORE-IMPORTS TO TRUE
           OPEN INPUT IMPORT-FILE
           PERFORM CHECK-QUEUE-STATUS
           PERFORM READ-QUEUE
           PERFORM UNTIL END-OF-IMPORT
               PERFORM APPLY-RECORD
               PERFORM READ-QUEUE
           END-PERFORM
           CLOSE IMPORT-FILE
           CLOSE INDEXED-DB
           PERFORM CHECK-DB-STATUS

           *> Every record is stored, so the queue can be emptied.
           OPEN OUTPUT IMPORT-FILE
           PERFORM CHECK-QUEUE-STATUS
           CLOSE IMPORT-FILE
           DISPLAY "[SPARTAN] Imported/updated records: " WS-COUNT
           STOP RUN.

       READ-QUEUE.
           READ IMPORT-FILE
               AT END SET END-OF-IMPORT TO TRUE
               NOT AT END ADD 1 TO WS-LINE
           END-READ
           IF NOT END-OF-IMPORT
               PERFORM CHECK-QUEUE-STATUS
           END-IF.

       VALIDATE-RECORD.
           IF IN-NODE-TYPE = SPACES OR IN-NODE-ID = SPACES
              OR IN-INTEGRITY IS NOT NUMERIC OR IN-DELTA-V IS NOT NUMERIC
              OR IN-EXCESS NOT = SPACES
               PERFORM REPORT-RECORD
           ELSE
               IF IN-INTEGRITY > 100
                   PERFORM REPORT-RECORD
               END-IF
           END-IF.

       REPORT-RECORD.
           ADD 1 TO WS-ERRORS
           DISPLAY "[SPARTAN] Invalid record " WS-LINE ": "
               FUNCTION TRIM(IMPORT-REC TRAILING).

       APPLY-RECORD.
           MOVE IN-NODE-ID TO DB-NODE-ID
           READ INDEXED-DB KEY IS DB-NODE-ID
               INVALID KEY
                   PERFORM MOVE-RECORD
                   WRITE DB-REC INVALID KEY CONTINUE END-WRITE
               NOT INVALID KEY
                   PERFORM MOVE-RECORD
                   REWRITE DB-REC INVALID KEY CONTINUE END-REWRITE
           END-READ
           PERFORM CHECK-DB-STATUS
           ADD 1 TO WS-COUNT.

       MOVE-RECORD.
           MOVE IN-NODE-TYPE TO DB-NODE-TYPE
           MOVE IN-NODE-ID TO DB-NODE-ID
           MOVE IN-INTEGRITY TO DB-INTEGRITY
           MOVE IN-DELTA-V TO DB-DELTA-V.

       CHECK-QUEUE-STATUS.
           IF WS-IMPORT-STATUS NOT = "00"
               DISPLAY "[SPARTAN] Import queue error, status " WS-IMPORT-STATUS
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.

       CHECK-DB-STATUS.
           IF WS-DB-STATUS NOT = "00"
               DISPLAY "[SPARTAN] Indexed DB error, status " WS-DB-STATUS
                   ". The queue was kept."
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.
