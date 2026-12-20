use std::{ pin::Pin, task::{ Context, Poll } };


#[ cfg( feature = "async_std" ) ] use async_std_crate::task::JoinHandle as AsyncStdJoinHandle;
#[ cfg( any( feature = "tokio_tp", feature = "tokio_ct" ) ) ] use tokio::task::JoinHandle as TokioJoinHandle;
#[ cfg( any( feature = "tokio_tp", feature = "tokio_ct" ) ) ] use std::task::ready;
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
}



#[ allow( dead_code ) ]
//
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

	// Since the other variants are behind feature flags, the generic won't be
	// used if we don't include this.
	//
	Phantom( std::marker::PhantomData<fn() -> T> ),
}



impl<T: 'static> Future for BlockingHandle<T>
{
	type Output = T;


	fn poll( self: Pin<&mut Self>, _cx: &mut Context<'_> ) -> Poll<Self::Output>
	{
		match &mut self.get_mut().0
		{
			#[ cfg(any( feature = "tokio_tp", feature = "tokio_ct" )) ]
			//
			InnerBh::Tokio( handle ) =>
			{
				match ready!( Pin::new(handle).poll(_cx) )
				{
					Ok(t) => Poll::Ready(t),

					// Resume the original panic, like the other executors do.
					//
					Err(e) if e.is_panic() => std::panic::resume_unwind( e.into_panic() ),

					Err(e) =>
					{
						panic!( "Task has been canceled. Are you dropping the executor too early? Error: {}", e )
					}
				}
			}

			#[ cfg( feature = "async_std"    ) ] InnerBh::AsyncStd   ( handle ) => Pin::new( handle ).poll(_cx) ,
			#[ cfg( feature = "async_global" ) ] InnerBh::AsyncGlobal( task   ) => Pin::new( task   ).poll(_cx) ,
			InnerBh::Phantom(_) => unreachable!()                                                               ,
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
