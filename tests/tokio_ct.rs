#![ cfg(all( not(target_arch = "wasm32"), feature = "tokio_ct" )) ]

//
// Tested:
//
// ✔ build a TokioCt from a currently entered runtime.
// ✔ build a TokioCt from a handle.
//
// ✔ pass a     TokioCt  to a function that takes exec: `impl Spawn`
// ✔ pass a    &TokioCt  to a function that takes exec: `&impl Spawn`
// ✔ pass a    &TokioCt  to a function that takes exec: `impl Spawn`
// ✔ pass a    &TokioCt  to a function that takes exec: `impl Spawn + Clone`
// ✔ pass a  Rc<TokioCt> to a function that takes exec: `impl Spawn`
// ✔ pass a     TokioCt  to a function that takes exec: `impl SpawnHandle`
// ✔ pass a  Rc<TokioCt> to a function that takes exec: `impl SpawnHandle`
// ✔ pass a    &TokioCt  to a function that takes exec: `&dyn SpawnHandle`
//
// ✔ pass a    TokioCt  to a function that takes exec: `impl LocalSpawn`
// ✔ pass a   &TokioCt  to a function that takes exec: `&impl LocalSpawn`
// ✔ pass a   &TokioCt  to a function that takes exec: `impl LocalSpawn`
// ✔ pass a   &TokioCt  to a function that takes exec: `impl LocalSpawn + Clone`
// ✔ pass a Rc<TokioCt> to a function that takes exec: `impl LocalSpawn`
// ✔ pass a    TokioCt  to a function that takes exec: `impl LocalSpawnHandle`
// ✔ pass a Rc<TokioCt> to a function that takes exec: `impl LocalSpawnHandle`
// ✔ pass a   &TokioCt  to a function that takes exec: `&dyn LocalSpawnHandle`
//
// ✔ we can spawn without being in a future running on block_on.
//
// ✔ pass a TokioCt to a function that requires a YieldNow.
// ✔ pass a TokioCt to a function that requires a SpawnBlocking.
// ✔ awaiting a BlockingHandle resumes the panic of the blocking task, with the original payload (also for spawn_blocking_dyn).
// ✔ awaiting a JoinHandle resumes the panic of the task, with the original payload.
// ✔ awaiting a JoinHandle from LocalSpawnHandle resumes the panic of the task, with the original payload.
// ✔ when a task spawned with Spawn panics, the executor keeps running tasks.
// ✔ pass a TokioCt to a function that requires a Timer.
// ✔ Verify TokioCt does not implement Timer when feature is not enabled.
// ✔ Verify Timeout future.
//
// ✔ Verify tokio_io works        when the tokio_io feature is     enabled.
// ✔ Verify tokio_io doesn't work when the tokio_io feature is not enabled.
//
// ✔ Joinhandle::detach allows task to keep running.
//
// ✔ shutdown_timeout doesn't wait for blocking tasks longer than the timeout.
// ✔ shutdown_background doesn't wait for blocking tasks.
// ✔ shutting down drops local tasks.
// ✔ shutting down fails and returns the executor if it's cloned or created from a handle.
//
mod common;

use
{
	common         :: { *                        } ,
	futures        :: { channel::mpsc, StreamExt } ,
	std::rc        :: { Rc                       } ,
	tokio::runtime :: { Handle                   } ,
};



// build from current.
//
#[ tokio::test ]
//
async fn build_from_current()
{
	let (tx, rx) = oneshot::channel();
	let exec     = TokioCt::try_current().expect( "create TokioCt from current" );


	let task = async move
	{
		let name = std::thread::current().name().expect( "some name" ).to_string();

		tx.send( name ).expect( "send on oneshot" );
	};


	exec.spawn( task ).expect( "spawn" );

	let output = exec.run_until(rx).await.expect( "read channel" );

	assert_eq!( output, "build_from_current" );
}



// build from a `Handle`.
//
#[ tokio::test ]
//
async fn build_from_handle()
{
	let (tx, rx) = oneshot::channel();
	let handle   = Handle::current();
	let exec     = TokioCt::try_from( handle ).expect( "create TokioCt from current" );


	let task = async move
	{
		let name = std::thread::current().name().expect( "some name" ).to_string();

		tx.send( name ).expect( "send on oneshot" );
	};


	exec.spawn( task ).expect( "spawn" );

	let output = exec.run_until(rx).await.expect( "read channel" );

	assert_eq!( output, "build_from_handle" );
}



// pass a TokioCt to a function that takes exec: `impl Spawn`
//
#[ test ]
//
fn spawn()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );
	let ex2          = exec.clone();


	let res = exec.block_on( async
	{
		increment( 4, ex2, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `&impl Spawn`
//
#[ test ]
//
fn spawn_ref()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_ref( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `impl Spawn`
//
#[ test ]
//
fn spawn_with_ref()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `impl Spawn + Clone`
//
#[ test ]
//
fn spawn_clone_with_ref()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_clone( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a Rc<TokioCt> to a function that takes exec: `impl Spawn`.
// Possible since futures 0.3.2.
//
#[ test ]
//
fn spawn_clone_with_rc()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_clone( 4, Rc::new(exec.clone()), tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a TokioCt to a function that takes exec: `impl SpawnHandle`
//
#[ test ]
//
fn spawn_handle()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );
	let res  = exec.block_on( increment_spawn_handle(4, exec.clone()) );

	assert_eq!( 5u8, res );
}


// pass an Rc<TokioCt> to a function that takes exec: `impl SpawnHandle`
//
#[ test ]
//
fn spawn_handle_arc()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );
	let res  = exec.block_on( increment_spawn_handle(4, Rc::new(exec.clone())) );

	assert_eq!( 5u8, res );
}


// pass a &TokioCt to a function that takes exec: `&dyn SpawnHandle`
//
#[ test ]
//
fn spawn_handle_os()
{
	let exec   = TokioCt::new().expect( "create tokio current thread" );
	let result = exec.block_on( increment_spawn_handle_os(4, &exec) );

	assert_eq!( 5u8, result );
}



// spawn a large number of tasks.
//
#[ test ]
//
fn spawn_handle_many()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( async move
	{
		let     amount = 1000;
		let mut rxs    = Vec::with_capacity( amount );


		for i in 0..amount
		{
			let (mut tx, rx) = mpsc::channel(3);

			rxs.push( rx.fold(0, |_, i| futures::future::ready(i)) );

			tokio::task::spawn_local( async move
			{
				tx.send(i).await.unwrap();
			});
		}


		futures::future::join_all(rxs).await;
	});
}



// ------------------ Local
//
// pass a TokioCt to a function that takes exec: `impl LocalSpawn`
//
#[ test ]
//
fn spawn_local()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_local( 4, exec.clone(), tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `&impl LocalSpawn`
//
#[ test ]
//
fn spawn_ref_local()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_ref_local( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `impl LocalSpawn`
//
#[ test ]
//
fn spawn_with_ref_local()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_local( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a &TokioCt to a function that takes exec: `impl LocalSpawn + Clone`
//
#[ test ]
//
fn spawn_clone_with_ref_local()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_clone_local( 4, &exec, tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a `Arc<TokioCt>` to a function that takes exec: `impl LocalSpawn`.
// Possible since futures 0.3.2.
//
#[ test ]
//
fn spawn_clone_with_rc_local()
{
	let (tx, mut rx) = mpsc::channel(1);
	let exec         = TokioCt::new().expect( "create tokio current thread" );


	let res = exec.block_on( async
	{
		increment_clone_local( 4, Rc::new(exec.clone()), tx );

		rx.next().await.expect( "Some" )
	});


	assert_eq!( 5u8, res );
}



// pass a [`TokioCt`] to a function that takes exec: `impl LocalSpawnHandle`
//
#[ test ]
//
fn spawn_handle_local()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );
	let res  = exec.block_on( increment_spawn_handle_local(4, exec.clone()) );

	assert_eq!( 5u8, *res );
}


// pass an `Rc<TokioCt>` to a function that takes exec: `impl LocalSpawnHandle`
//
#[ test ]
//
fn spawn_handle_rc_local()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );
	let res  = exec.block_on( increment_spawn_handle_local(4, Rc::new(exec.clone())) );

	assert_eq!( 5u8, *res );
}


// pass a `&TokioCt` to a function that takes exec: `&dyn LocalSpawnHandle`
//
#[ test ]
//
fn spawn_handle_local_os()
{
	let exec   = TokioCt::new().expect( "create tokio current thread" );
	let result = exec.block_on( increment_spawn_handle_os(4, &exec) );

	assert_eq!( 5u8, result );
}



// make sure we can spawn without being in a future running on block_on.
//
#[ test ]
//
fn spawn_outside_block_on()
{
	let (mut tx, mut rx) = mpsc::channel(1);
	let exec             = TokioCt::new().expect( "create tokio current thread" );


	exec.spawn( async move
	{
		tx.send( "hello" ).await.expect( "send hello" );

	}).expect( "spawn" );


	let result = exec.block_on( async move
	{
		rx.next().await.expect( "receive hello" )
	});

	assert_eq!( "hello", result );
}



// [`Joinhandle::detach`] allows task to keep running.
//
#[ test ]
//
fn join_handle_detach()
{
	let exec             = TokioCt::new().expect( "create tokio current thread" );
	let (in_tx , in_rx ) = oneshot::channel();
	let (out_tx, out_rx) = oneshot::channel();


	let handle = exec.spawn_handle( async move
	{
		let content = in_rx.await.expect( "receive on in" );

		out_tx.send( content ).expect( "send on out" );

	}).expect( "spawn task" );


	// This moves out handle and drops it.
	//
	handle.detach();

	exec.block_on( async move
	{
		in_tx.send(5u8).expect( "send on in" );

		assert_eq!( out_rx.await, Ok(5) );
	});
}



// pass a TokioCt to a function that requires a YieldNow.
//
#[ test ]
//
fn yield_run_subtask_first() -> DynResult<()>
{
	let exec = TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( try_yield_now(&exec) )
}


// pass a TokioCt to a function that requires a YieldNow.
//
#[ test ]
//
fn yield_run_subtask_last() -> DynResult<()>
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( without_yield_now(exec) )
}


// pass a TokioCt to a function that requires a SpawnBlocking.
//
#[ test ]
//
fn spawn_blocking() -> DynResult<()>
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( blocking(exec) )
}


// pass an TokioCt to a function that requires a Timer.
//
#[ cfg(any( feature = "timer", feature = "tokio_timer" )) ]
#[ test ]
//
fn timer_should_wake_local()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( timer_should_wake_up_local(exec.clone()) );
}


// pass an TokioCt to a function that requires a Timer.
//
#[ cfg(any( feature = "timer", feature = "tokio_timer" )) ]
#[ test ]
//
fn run_timeout()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( timeout(exec) );
}


// pass an TokioCt to a function that requires a Timer.
//
#[ cfg(any( feature = "timer", feature = "tokio_timer" )) ]
#[ test ]
//
fn run_dont_timeout()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( dont_timeout(exec) );
}


// Verify TokioCt does not implement Timer when feature is not enabled.
//
#[ cfg(not(any( feature = "timer", feature = "tokio_timer" ))) ]
#[ test ]
//
fn no_feature_no_timer()
{
	static_assertions::assert_not_impl_any!( TokioCt: Timer );
}


// Verify tokio_io works when the tokio_io feature is enabled.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn tokio_io() -> DynResult<()>
{
	let exec = TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( tokio_io::tcp(exec.clone()) )
}


// Verify tokio_io doesn't work when the tokio_io feature is not enabled.
//
#[ cfg(not( feature = "tokio_io" )) ]
#[ test ]
#[ should_panic ]
//
fn no_tokio_io()
{
	let exec = TokioCt::new().expect( "create tokio current thread" );

	let test = async
	{
		let _ = tokio_io::socket_pair().await.expect( "socket_pair" );
	};

	exec.block_on( test );
}


// shutdown_timeout doesn't wait for a blocking task that runs longer than the timeout.
//
#[ test ]
//
fn shutdown_timeout()
{
	let exec  = TokioCt::new().expect( "create tokio current thread" );
	let _task = exec.spawn_blocking( || std::thread::sleep( Duration::from_secs(10) ) );
	let start = std::time::Instant::now();

	exec.shutdown_timeout( Duration::from_millis(100) ).expect( "shutdown" );

	assert!( start.elapsed() < Duration::from_secs(5) );
}


// shutdown_background doesn't wait for a blocking task.
//
#[ test ]
//
fn shutdown_background()
{
	let exec  = TokioCt::new().expect( "create tokio current thread" );
	let _task = exec.spawn_blocking( || std::thread::sleep( Duration::from_secs(10) ) );
	let start = std::time::Instant::now();

	exec.shutdown_background().expect( "shutdown" );

	assert!( start.elapsed() < Duration::from_secs(5) );
}



// Shutting down drops tasks that live in the LocalSet.
//
#[ test ]
//
fn shutdown_drops_local_tasks()
{
	struct Guard( Arc<AtomicBool> );


	impl Drop for Guard
	{
		fn drop( &mut self )
		{
			self.0.store( true, SeqCst );
		}
	}


	let exec    = TokioCt::new().expect( "create tokio current thread" );
	let dropped = Arc::new( AtomicBool::new(false) );
	let guard   = Guard( dropped.clone() );


	exec.spawn_local( async move
	{
		let _guard = guard;

		std::future::pending::<()>().await;

	}).expect( "spawn" );


	exec.shutdown_background().expect( "shutdown" );

	assert!( dropped.load(SeqCst) );
}



// Shutting down a clone fails and gives the executor back, which keeps working.
//
#[ test ]
//
fn shutdown_cloned()
{
	let exec  = TokioCt::new().expect( "create tokio current thread" );
	let clone = exec.clone();


	let Err( TokioCtErr::Cloned(returned) ) = clone.shutdown_background()

	else
	{
		panic!( "shutting down a clone should fail" );
	};


	assert_eq!
	(
		5,
		returned.block_on(async
		{
			5
		}),
	);

	drop( exec );

	returned.shutdown_background().expect( "shutdown last copy" );
}



// Shutting down an executor created from a Handle fails, the runtime isn't ours.
//
#[ test ]
//
fn shutdown_from_handle()
{
	let rt   = tokio::runtime::Builder::new_current_thread().build().expect( "build runtime" );
	let exec = TokioCt::try_from( rt.handle().clone() ).expect( "create TokioCt from handle" );

	let Err( TokioCtErr::Handle(_) ) = exec.shutdown_timeout( Duration::from_millis(100) )

	else
	{
		panic!( "shutting down an executor created from a handle should fail" );
	};
}


// Awaiting a BlockingHandle resumes the panic of the blocking task.
//
#[ test ]
//
fn spawn_blocking_panic()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	assert_task_panic( || exec.block_on( blocking_panic(exec) ) );
}


// Awaiting a BlockingHandle from spawn_blocking_dyn resumes the panic of the blocking task.
//
#[ test ]
//
fn spawn_blocking_dyn_panic()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	assert_task_panic( || exec.block_on( blocking_panic_dyn(exec) ) );
}


// Awaiting a JoinHandle resumes the panic of the task.
//
#[ test ]
//
fn spawn_handle_panics()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	assert_task_panic( || exec.block_on( spawn_handle_panic(exec) ) );
}


// Awaiting a JoinHandle from LocalSpawnHandle resumes the panic of the task.
//
#[ test ]
//
fn spawn_handle_local_panics()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	assert_task_panic( || exec.block_on( local_spawn_handle_panic(exec) ) );
}


// When a task spawned with Spawn panics, the executor keeps running tasks.
//
#[ test ]
//
fn spawn_panic_keeps_running_tasks()
{
	let exec = &TokioCt::new().expect( "create tokio current thread" );

	exec.block_on( spawn_panic_keeps_running(exec) );
}
