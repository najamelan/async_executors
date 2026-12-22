# TODO:

- async-io also provides a timer. So maybe in async-global-executor if async-io is already enabled, we should use
  that instead of futures-timer.
- implement Timer for futures-timer?
- verify unwind safety of all our public types and make sure the traits are correctly implemented or not.
  JoinHandle and (since 0.9.0) BlockingHandle are neither UnwindSafe nor RefUnwindSafe.

- test for JoinHandle being Send when Out is Send. Currently was caught just by an example.
- test what happens when creating 2 LocalExecutor in one thread.

- should LocalSpawnHandle imply SpawnHandle? If you can spawn a !Send future, normally you can always spawn a Send one.
  It would mean that API's that take in a LocalSpawnHandle can also use spawn_handle. Eg. nursery can impl Nurse also on
  an executor that is `impl LocalSpawnHandle<T>`. What does futures do with Spawn and LocalSpawn?

- wrapping the executors of the futures library would make it easier to interop with TokioCt if they were wrapped and we put block_on on the wrapper for consistent api. For running entire test suits on different executors for example. That is because with tokio ct you have to call block_on.
