#![ cfg(not( target_os = "unknown" )) ]

//
// Tested:
//
// ✔ BlockingHandle::std_thread returns the output of the closure.
// ✔ implement SpawnBlocking with BlockingHandle::std_thread and pass it to a function that requires a SpawnBlocking.
// ✔ same for a function that requires an object safe SpawnBlocking.
// ✔ awaiting the handle resumes the panic of the thread, with the original payload.
// ✔ same through spawn_blocking_dyn.
// ✔ dropping the handle lets the thread run on.
//
mod common;

use common::*;


// An executor that runs every blocking task on its own thread.
//
#[ derive( Debug, Clone, Copy ) ]
//
struct ThreadPerTask;


impl<R: Send + 'static> SpawnBlocking<R> for ThreadPerTask
{
	fn spawn_blocking<F>( &self, f: F ) -> BlockingHandle<R>

		where F   : FnOnce() -> R + Send + 'static ,
		      Self: Sized                          ,

	{
		BlockingHandle::std_thread(f).expect( "spawn thread" )
	}


	fn spawn_blocking_dyn( &self, f: Box< dyn FnOnce() -> R + Send > ) -> BlockingHandle<R>
	{
		BlockingHandle::std_thread(f).expect( "spawn thread" )
	}
}



// BlockingHandle::std_thread returns the output of the closure.
//
#[ test ]
//
fn std_thread_output() -> DynResult<()>
{
	let handle = BlockingHandle::std_thread( || 5u8 )?;

	assert_eq!( 5, block_on(handle) );

	Ok(())
}


// Pass a ThreadPerTask to a function that requires a SpawnBlocking.
//
#[ test ]
//
fn spawn_blocking() -> DynResult<()>
{
	block_on( blocking(ThreadPerTask) )
}


// Pass a ThreadPerTask to a function that requires an object safe SpawnBlocking.
//
#[ test ]
//
fn spawn_blocking_void() -> DynResult<()>
{
	block_on( blocking_void(&ThreadPerTask) )
}


// Awaiting the handle resumes the panic of the thread.
//
#[ test ]
//
fn spawn_blocking_panic()
{
	assert_task_panic( || block_on( blocking_panic(ThreadPerTask) ) );
}


// Awaiting the handle from spawn_blocking_dyn resumes the panic of the thread.
//
#[ test ]
//
fn spawn_blocking_dyn_panic()
{
	assert_task_panic( || block_on( blocking_panic_dyn(&ThreadPerTask) ) );
}



// Dropping the handle lets the thread run on.
//
#[ test ]
//
fn drop_handle_detaches()
{
	let (tx, rx) = oneshot::channel();


	let handle = BlockingHandle::std_thread( move ||
	{
		std::thread::sleep( Duration::from_millis(10) );

		tx.send(5u8).expect( "send" );

	}).expect( "spawn thread" );


	drop( handle );

	assert_eq!( Ok(5), block_on(rx) );
}
