use
{
	blanket              :: { blanket               } ,
	crate                :: { JoinHandle            } ,
	futures_task         :: { FutureObj, SpawnError } ,
	futures_util::future :: { FutureExt             } ,
};


/// Lets you spawn and get a [JoinHandle] to await the output of a future.
///
/// This trait works much like the [`Spawn`](futures_task::Spawn) trait from the futures library.
/// It takes a [`FutureObj`] so we can hopefully make it `no_std` compatible when needed. This
/// also allows it to be object safe.  For convenience, there is [`SpawnHandleExt`] which allows you
/// to spawn a generic future directly without having to manually make the [`FutureObj`].
///
/// [`SpawnHandleExt`] is automatically implemented but must be in scope, so this works:
///
/// ```rust
/// use async_executors::{ SpawnHandle, SpawnHandleExt };
///
/// async fn need_exec( exec: impl SpawnHandle<()> )
/// {
///    let join_handle = exec.spawn_handle( async {} ).expect( "spawn" );
///
///    join_handle.await;
/// }
/// ```
///
/// and so does this:
///
/// ```rust
/// use async_executors::{ SpawnHandle, SpawnHandleExt };
///
/// async fn need_exec( exec: Box< dyn SpawnHandle<()> > )
/// {
///    let join_handle = exec.spawn_handle( async {} ).expect( "spawn" );
///
///    join_handle.await;
/// }
/// ```
///
/// One inconvenience of it having to be object safe is that the trait needs to be generic over the
/// output parameter. This can be annoying if you need an executor that can spawn futures with different
/// output parameters. Normally you should always be able to know which ones you need. If not
/// you will have to make the type that stores the executor generic over the output type as well.
///
/// So to enable several output types you can use the
/// [following workaround](https://github.com/najamelan/async_executors/tree/master/examples/spawn_handle_multi.rs).
/// You can also use the [trait-set](https://crates.io/crates/trait-set) crate to make that [more streamlined](https://github.com/najamelan/async_executors/tree/master/examples/trait_set.rs).
///
/// Every executor in this crate implements `SpawnHandle<Out>` for every `Out`, so requiring more output
/// types never excludes one of them. In a library, adding an output type to the bounds of a public function
/// still breaks clients whose own bounds only promise the old ones. Export a trait with a blanket impl like in
/// the examples above and use it in your public API. Your clients only name your trait, so you can add output
/// types to it later without breaking clients that use the executors from this crate.
///
/// If you can't list the output types up front, [`SpawnExt::spawn_with_handle`](futures_util::task::SpawnExt::spawn_with_handle)
/// from the futures library spawns a future with any output type on everything that implements
/// [`Spawn`](futures_task::Spawn), `dyn Spawn` included. It returns a [`RemoteHandle`](futures_util::future::RemoteHandle)
/// instead of a [`JoinHandle`], so on tokio it doesn't use the native join handle.
//
#[ blanket(derive( Ref, Mut, Box, Arc, Rc )) ]
//
pub trait SpawnHandle<Out: 'static + Send>
{
	/// Spawn a future and return a [`JoinHandle`] that can be awaited for the output of the future.
	//
	fn spawn_handle_obj( &self, future: FutureObj<'static, Out> ) -> Result< JoinHandle<Out>, SpawnError >;
}


/// Convenience trait for passing in a generic future to [`SpawnHandle`]. Much akin to `Spawn` and `SpawnExt` in the
/// futures library.
//
pub trait SpawnHandleExt<Out: 'static + Send>: SpawnHandle<Out>
{
	/// Spawn a future and return a [JoinHandle] that can be awaited for the output of the future.
	//
	fn spawn_handle( &self, future: impl Future<Output = Out> + Send + 'static )

		-> Result< JoinHandle<Out>, SpawnError >;
}


impl<T, Out> SpawnHandleExt<Out> for T

	where T  : SpawnHandle<Out> + ?Sized ,
	      Out: 'static + Send            ,

{
	fn spawn_handle( &self, future: impl Future<Output = Out> + Send + 'static )

		-> Result< JoinHandle<Out>, SpawnError >
	{
		self.spawn_handle_obj( FutureObj::new(future.boxed()) )
	}
}
