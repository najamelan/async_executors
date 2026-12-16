use
{
	async_executors  :: { TokioCt                   } ,
	futures::channel :: { oneshot, oneshot::Sender  } ,
	futures::task    :: { LocalSpawn, LocalSpawnExt } ,
	std::rc          :: { Rc                        } ,
};


fn lib_function( exec: impl LocalSpawn, tx: Sender<String> )
{
	exec.spawn_local( async
	{
		let not_send = Rc::new(5);

		tx.send( format!("I can spawn a !Send future from a library with tokio runtime: {}", &not_send) )

			.expect( "send string" );

	}).expect( "spawn task" );
}



fn main()
{
	// If you need to configure tokio, you can use `tokio::runtimer::Builder`
	// to create your runtime and then create the `TokioCt` from it.
	//
	let exec = TokioCt::new().expect( "create tokio threadpool" );


	let program = async
	{
		let (tx, rx) = oneshot::channel();

		lib_function( &exec, tx );

		println!( "{}", rx.await.expect("receive on channel") );
	};


	exec.block_on( program );
}
