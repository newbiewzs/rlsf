pub trait FragmentStats{
    fn free_stats(&self)->(usize,usize,usize);
    fn metadata_bytes(&self)->usize;
}

impl<'pool,const ROWS:usize> FragmentStats
    for Tlsf<'pool,u32,u32,28,32,ROWS>{

    fn free_stats(&self)->(usize,usize,usize){
        let mut total=0usize;
        let mut largest=0usize;
        let mut count=0usize;

        for fl in 0..ROWS{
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

impl<'pool,const SLLEN:usize> DynamicCore<'pool,SLLEN>{
    fn collect_free_stats(&self)->(usize,usize,usize){
        let mut total=0usize;
        let mut largest=0usize;
        let mut count=0usize;

        for fl in 0..self.rows(){
            for sl in 0..SLLEN{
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
}

impl<'pool> FragmentStats for DynamicTlsf<'pool>{
    fn free_stats(&self)->(usize,usize,usize){
        match self{
            Self::Sli3(x)=>x.collect_free_stats(),
            Self::Sli4(x)=>x.collect_free_stats(),
            Self::Sli5(x)=>x.collect_free_stats(),
        }
    }

    fn metadata_bytes(&self)->usize{
        self.metadata_size()+core::mem::size_of_val(self)
    }
}