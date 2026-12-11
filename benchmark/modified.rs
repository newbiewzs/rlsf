use rlsf::{Tlsf,DynamicTlsf};

impl<'pool,const ROWS:usize> Allocator
    for Tlsf<'pool,u32,u32,28,32,ROWS>{

    #[inline]
    fn alloc(&mut self,layout:Layout)->Option<NonNull<u8>>{
        self.allocate(layout)
    }

    #[inline]
    unsafe fn free(&mut self,ptr:NonNull<u8>,align:usize){
        self.deallocate(ptr,align);
    }
}

impl<'pool> Allocator for DynamicTlsf<'pool>{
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
    {
        let mut pool=vec![MaybeUninit::<u8>::uninit();POOL_SIZE];
        let mut tlsf=Tlsf::<u32,u32,28,32,28>::new();

        tlsf.insert_free_block(&mut pool);

        eprintln!(
            "linear metadata: {}",
            mem::size_of_val(&tlsf)
        );

        benchmark("linear",&mut tlsf);
    }

    {
        let mut pool=vec![MaybeUninit::<u8>::uninit();POOL_SIZE];
        let mut tlsf=Tlsf::<u32,u32,28,32,24>::new();

        tlsf.insert_free_block(&mut pool);

        eprintln!(
            "compact metadata: {}",
            mem::size_of_val(&tlsf)
        );

        benchmark("compact",&mut tlsf);
    }

    {
        let mut pool=vec![MaybeUninit::<u8>::uninit();POOL_SIZE];

        let tlsf=Tlsf::<u32,u32,28,32,24>::new_in_pool(
            &mut pool
        ).unwrap();

        eprintln!(
            "in_pool metadata: {}",
            mem::size_of_val(tlsf)
        );

        benchmark("in_pool",tlsf);
    }

    for sli in [5,4,3]{
        let mut pool=vec![MaybeUninit::<u8>::uninit();POOL_SIZE];

        let mut tlsf=DynamicTlsf::new_with_sli(
            &mut pool,sli
        ).unwrap();

        eprintln!(
            "dynamic_sli{} rows: {}, metadata: {}, handle: {}",
            sli,tlsf.rows(),tlsf.metadata_size(),
            mem::size_of_val(&tlsf)
        );

        benchmark(&format!("dynamic_sli{}",sli),&mut tlsf);
    }
}