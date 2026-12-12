pub trait FragmentStats{
    fn free_stats(&self)->(usize,usize,usize);
    fn metadata_bytes(&self)->usize;
}

impl<'pool> FragmentStats for Tlsf<'pool,u32,u32,28,32>{
    fn free_stats(&self)->(usize,usize,usize){
        let mut total=0usize;
        let mut largest=0usize;
        let mut count=0usize;

        for fl in 0..28{
            for sl in 0..32{
                let mut current=self.first_free[fl][sl];

                while let Some(block)=current{
                    unsafe{
                        let size=block.as_ref().common.size&SIZE_SIZE_MASK;

                        total+=size;
                        largest=largest.max(size);
                        count+=1;

                        current=block.as_ref().next_free;
                    }
                }
            }
        }

        (total,largest,count)
    }

    fn metadata_bytes(&self)->usize{
        core::mem::size_of_val(self)
    }
}