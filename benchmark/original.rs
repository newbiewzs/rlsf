use rlsf::Tlsf;

impl<'pool> Allocator for Tlsf<'pool,u32,u32,28,32>{
    #[inline]
    fn alloc(&mut self,layout:Layout)->Option<NonNull<u8>>{
        self.allocate(layout)
    }

    #[inline]
    unsafe fn free(&mut self,ptr:NonNull<u8>,align:usize){
        self.deallocate(ptr,align);
    }
}

fn main(){
    let mut pool=vec![MaybeUninit::<u8>::uninit();POOL_SIZE];
    let mut tlsf=Tlsf::<u32,u32,28,32>::new();

    tlsf.insert_free_block(&mut pool);

    eprintln!(
        "original metadata: {}",
        mem::size_of_val(&tlsf)
    );

    benchmark("original",&mut tlsf);
}