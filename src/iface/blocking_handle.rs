use
{
	futures_channel :: { oneshot                                                      } ,
	std             :: { io, panic::{ catch_unwind, resume_unwind, AssertUnwindSafe } } ,
	std             :: { pin::Pin, task::{ ready, Context, Poll }, thread             } ,
};


#[ cfg( feature = "async_std" ) ] use async_std_crate::task::JoinHandle as AsyncStdJoinHandle;
#[ cfg( any( feature = "tokio_tp", feature = "tokio_ct" ) ) ] use tokio::task::JoinHandle as TokioJoinHandle;
#[ cfg( feature = "async_global"                          ) ] use async_global_executor::Task as AsyncGlobalTask;


/// A framework agnostic BlockingHandle type. This is returned by [`SpawnBlocking`](crate::SpawnBlocking).
/// Await this handle for the output of the task. As opposed to a [`JoinHandle`](crate::JoinHandle), you can't cancel a blocking
/// task once it has started running. If you drop this after the task starts running, it will just detach
/// and let the task run in the background.
///
/// # Panics
///
/// When the blocking task panics, awaiting the handle resumes the panic with the original payload.
//
#[ derive( Debug ) ]
//
pub struct BlockingHandle<T>( InnerBh<T> );


impl<T> BlockingHandle<T>
{
	/// Make a wrapper around [`tokio::task::JoinHandle`].
	//
	#[ cfg(any( feature = "tokio_tp", feature = "tokio_ct" )) ]
	//
	pub fn tokio( handle: TokioJoinHandle<T> ) -> Self
	{
		Self( InnerBh::Tokio(handle) )
	}


	/// Make a wrapper around the [`Task`](async_global_executor::Task) returned by
	/// [`async_global_executor::spawn_blocking`].
	//
	#[ cfg( feature = "async_global" ) ]
	//
	pub fn async_global( task: AsyncGlobalTask<T> ) -> Self
	{
		Self( InnerBh::AsyncGlobal(task) )
	}


	/// Make a wrapper around [`async_std::task::JoinHandle`](async_std_crate::task::JoinHandle).
	//
	#[ cfg( feature = "async_std" ) ]
	//
	pub fn async_std( handle: AsyncStdJoinHandle<T> ) -> Self
	{
		Self( InnerBh::AsyncStd(handle) )
	}



	/// Run `f` on a new [`std::thread`] and return a handle to await its output. This works without any
	/// executor, eg. to implement [`SpawnBlocking`](crate::SpawnBlocking) for your own executor.
	///
	/// The handle is woken when the thread finishes. Dropping it lets the thread run on in the background.
	///
	/// # Errors
	///
	/// When the OS fails to create the thread, see [`std::thread::Builder::spawn`].
	//
	pub fn std_thread<F>( f: F ) -> io::Result<Self>

		where F: FnOnce() -> T + Send + 'static ,
		      T: Send + 'static                 ,

	{
		let (tx, rx) = oneshot::channel();


		thread::Builder::new().spawn( move ||
		{
			// std catches the panic too, but only hands it to `JoinHandle::join`, which blocks. Catch it here
			// so it goes through the channel, which wakes the task awaiting the handle.
			//
			// AssertUnwindSafe: std does the same internally. We never touch the state of `f` after it panicked,
			// we only pass on the payload. Requiring `F: UnwindSafe` would be stricter than thread::spawn.
			//
			let result = catch_unwind( AssertUnwindSafe(f) );

			// If the handle was dropped, nobody wants the output.
			//
			let _ = tx.send( result );
		})?;


		Ok(Self( InnerBh::StdThread(rx) ))
	}
}



enum InnerBh<T>
{
	/// Wrapper around tokio JoinHandle.
	//
	#[ cfg(any( feature = "tokio_tp", feature = "tokio_ct" )) ]
	//
	Tokio( TokioJoinHandle<T> ),

	/// Wrapper around async-global-executor blocking task.
	//
	#[ cfg( feature = "async_global" ) ]
	//
	AsyncGlobal( AsyncGlobalTask<T> ),

	/// Wrapper around AsyncStd JoinHandle.
	//
	#[ cfg( feature = "async_std" ) ]
	//
	AsyncStd( AsyncStdJoinHandle<T> ),

	/// Output of a std::thread, including its panic payload.
	//
	StdThread( oneshot::Receiver< thread::Result<T> > ),
}



impl<T: 'static> Future for BlockingHandle<T>
{
	type Output = T;


	fn poll( self: Pin<&mut Self>, cx: &mut Context<'_> ) -> Poll<Self::Output>
	{
		match &mut self.get_mut().0
		{
			#[ cfg(any( feature = "tokio_tp", feature = "tokio_ct" )) ]
			//
			InnerBh::Tokio( handle ) =>
			{
				match ready!( Pin::new(handle).poll(cx) )
				{
					Ok(t) => Poll::Ready(t),

					// Resume the original panic, like the other executors do.
					//
					Err(e) if e.is_panic() => resume_unwind( e.into_panic() ),

					Err(e) =>
					{
						panic!( "Task has been canceled. Are you dropping the executor too early? Error: {}", e )
					}
				}
			}

			#[ cfg( feature = "async_std"    ) ] InnerBh::AsyncStd   ( handle ) => Pin::new( handle ).poll(cx) ,
			#[ cfg( feature = "async_global" ) ] InnerBh::AsyncGlobal( task   ) => Pin::new( task   ).poll(cx) ,

			InnerBh::StdThread(rx) => match ready!( Pin::new(rx).poll(cx) )
			{
				Ok( Ok(t)        ) => Poll::Ready(t)           ,
				Ok( Err(payload) ) => resume_unwind( payload ) ,

				// The thread always sends, even when `f` panics.
				//
				Err(_) => unreachable!( "the std::thread dropped the sender without sending" )
			}
		}
	}
}



impl<T> std::fmt::Debug for InnerBh<T>
{
	fn fmt( &self, f: &mut std::fmt::Formatter<'_> ) -> std::fmt::Result
	{
		write!( f, "InnerBh" )
	}
}
