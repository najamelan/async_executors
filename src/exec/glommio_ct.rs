use
{
	crate         :: { JoinHandle, LocalSpawnHandle, SpawnHandle, YieldNow    } ,
	futures_task  :: { FutureObj, LocalSpawn, Spawn, SpawnError               } ,
	futures_util  :: { future::LocalFutureObj, task::LocalSpawnExt, FutureExt } ,
	glommio_crate :: { GlommioError, LocalExecutor, LocalExecutorBuilder      } ,
	std           :: { future::Future, panic::AssertUnwindSafe, rc::Rc        } ,
};


/// Single threaded [glommio](https://docs.rs/glommio-ng) executor. This executor works
/// on Linux 5.8+ only.
///
/// You will probably need to augment your rlimit_memlock. See glommio documentation
/// for details.
///
/// This always has io_uring enabled. It talks to io_uring through the pure Rust `io-uring` crate,
/// so no C code is involved.
///
/// Glommio has some specific behavior. It will always poll spawned tasks immediately,
/// so a spawned task will pre-empt the currently running task until its first await.
///
/// When it comes to YieldNow, glommio does not yield unless the task has been running for
/// some time. The glommio method is actually called `yield_if_needed`.
///
/// # Panics
///
/// Calling spawn from outside [`block_on`](GlommioCt::block_on) will panic.
///
/// When a task spawned with [`Spawn`] or [`LocalSpawn`] panics, the panic is caught and the
/// executor keeps running, like on the other executors. Glommio itself would let the panic
/// unwind out of [`block_on`](GlommioCt::block_on). Await a [`JoinHandle`] to get the panic of a task.
//
#[ derive( Debug, Clone ) ]
#[ cfg_attr( nightly, doc(cfg( feature = "glommio" )) ) ]
//
pub struct GlommioCt
{
	exec: Rc<LocalExecutor>,
}



impl GlommioCt
{
	/// Create an executor. Note: in order to spawn you need to run [`block_on`](Self::block_on).
	//
	pub fn new( builder: LocalExecutorBuilder ) -> Result< Self, GlommioError<()> >
	{
		let exec = Rc::new( builder.make()? );

		Ok( Self { exec } )
	}


	/// Runs the executor until the given future completes.
	/// This is the entry point of the executor. Calls to spawn will only work from the
	/// context of the future provided here.
	//
	pub fn block_on<F: Future>( &self, future: F ) -> F::Output
	{
		self.exec.run( future )
	}
}



impl LocalSpawn for GlommioCt
{
	fn spawn_local_obj( &self, future: LocalFutureObj<'static, ()> ) -> Result<(), SpawnError>
	{
		// Tokio, async-std and async-global-executor do the same for tasks nobody awaits. The panic
		// hook has already reported the panic. State the task shares with other tasks can be left
		// inconsistent, which is why futures should be unwind safe, see the readme.
		//
		let future = AssertUnwindSafe( future ).catch_unwind().map( drop );

		glommio_crate::spawn_local( future ).detach();

		Ok(())
	}
}



impl<Out: 'static> LocalSpawnHandle<Out> for GlommioCt
{
	fn spawn_handle_local_obj( &self, future: LocalFutureObj<'static, Out> ) -> Result< JoinHandle<Out>, SpawnError >
	{
		let (remote, handle) = future.remote_handle();

		glommio_crate::spawn_local( remote ).detach();

		Ok( JoinHandle::remote_handle(handle) )
	}
}


impl Spawn for GlommioCt
{
	fn spawn_obj( &self, future: FutureObj<'static, ()> ) -> Result<(), SpawnError>
	{
		self.spawn_local( future )
	}
}


impl<Out: Send + 'static> SpawnHandle<Out> for GlommioCt
{
	fn spawn_handle_obj( &self, future: FutureObj<'static, Out> ) -> Result< JoinHandle<Out>, SpawnError >
	{
		let (remote, handle) = future.remote_handle();

		glommio_crate::spawn_local( remote ).detach();

		Ok( JoinHandle::remote_handle(handle) )
	}
}


#[ cfg( feature = "timer" ) ]
//
impl crate::Timer for GlommioCt
{
	fn sleep( &self, dur: std::time::Duration ) -> futures_core::future::BoxFuture<'static, ()>
	{
		futures_timer::Delay::new(dur).boxed()
	}
}



impl YieldNow for GlommioCt
{
	/// Await this future in order to yield to the executor.
	//
	fn yield_now( &self ) -> crate::YieldNowFut
	{
		// only yield if any other tasks are waiting.
		//
		if glommio_crate::executor().need_preempt()
		{
			crate::YieldNowFut { done: false }
		}

		else
		{
			// This will return Ready immediately.
			//
			crate::YieldNowFut { done: true }
		}
	}
}



#[ cfg( test ) ]
//
mod tests
{
	use super::*;


	// It's important that this is not Send, as we allow spawning !Send futures on it.
	//
	static_assertions::assert_not_impl_any!( GlommioCt: Send, Sync );
}
