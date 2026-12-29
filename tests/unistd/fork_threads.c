// Forks and executes while other threads allocate memory, and open and close files.
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define THREADS 3
#define FDS 8
#define TIMEOUT_MS 5000

static atomic_int stop;

static void *worker(void *arg) {
    unsigned seed = (unsigned)(size_t)arg;
    while (!atomic_load(&stop)) {
        int fds[FDS];
        for (int i = 0; i < FDS; i++) {
            seed = seed * 1103515245 + 12345;
            void *p = malloc(16 + (seed >> 16) % 4096);
            fds[i] = open("/dev/null", O_RDWR | O_CLOEXEC);
            free(p);
        }
        for (int i = 0; i < FDS; i++) {
            if (fds[i] >= 0) {
                close(fds[i]);
            }
        }
    }
    return NULL;
}

// The exit status tells which step failed.
static void child(const char *self) {
    int fds[2 * FDS];
    for (int i = 0; i < 2 * FDS; i++) {
        void *p = malloc(100 * (i + 1));
        if (p == NULL) {
            _exit(10);
        }
        fds[i] = open("/dev/null", O_RDWR | O_CLOEXEC);
        if (fds[i] < 0) {
            _exit(errno == EEXIST ? 11 : 12);
        }
        free(p);
    }
    for (int i = 0; i < 2 * FDS; i++) {
        if (close(fds[i]) != 0) {
            _exit(13);
        }
    }
    char *args[] = {(char *)self, "child", NULL};
    execvp(self, args);
    _exit(14);
}

int main(int argc, char **argv) {
    if (argc > 1 && strcmp(argv[1], "child") == 0) {
        return 0;
    }
    int rounds = argc > 1 ? atoi(argv[1]) : 100;

    pthread_t threads[THREADS];
    for (size_t i = 0; i < THREADS; i++) {
        if (pthread_create(&threads[i], NULL, worker, (void *)(i + 1)) != 0) {
            puts("pthread_create failed");
            return EXIT_FAILURE;
        }
    }

    int failed = 0;
    for (int round = 0; round < rounds && failed < 20; round++) {
        pid_t pid = fork();
        if (pid == 0) {
            child(argv[0]);
        }
        if (pid < 0) {
            printf("round %d: fork: %s\n", round, strerror(errno));
            failed++;
            continue;
        }

        int status = 0;
        pid_t res = 0;
        for (int ms = 0; ms < TIMEOUT_MS; ms++) {
            res = waitpid(pid, &status, WNOHANG);
            if (res != 0) {
                break;
            }
            struct timespec ts = {.tv_sec = 0, .tv_nsec = 1000000};
            nanosleep(&ts, NULL);
        }
        if (res == 0) {
            printf("round %d: the child hangs\n", round);
            kill(pid, SIGKILL);
            waitpid(pid, &status, 0);
            failed++;
        } else if (res != pid || status != 0) {
            printf("round %d: waitpid %d, status %#x\n", round, (int)res, status);
            failed++;
        }
    }

    atomic_store(&stop, 1);
    for (int i = 0; i < THREADS; i++) {
        pthread_join(threads[i], NULL);
    }
    printf("failed rounds: %d\n", failed);
    return failed == 0 ? EXIT_SUCCESS : EXIT_FAILURE;
}
