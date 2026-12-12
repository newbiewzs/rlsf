use std::alloc::Layout;
use std::mem::{self,MaybeUninit};
use std::ptr::NonNull;
use std::time::Instant;

const POOL_SIZE:usize=16*1024*1024;
#[cfg(not(bench_b2))]
const WARMUP:usize=10000;

#[cfg(not(bench_b2))]
const REPEAT:usize=200000;

#[cfg(not(bench_b2))]
const ROUNDS:usize=15;

trait Allocator{
    fn alloc(&mut self,layout:Layout)->Option<NonNull<u8>>;
    unsafe fn free(&mut self,ptr:NonNull<u8>,align:usize);
}

#[cfg(not(bench_b2))]
#[inline(never)]
fn run<A:Allocator>(allocator:&mut A,layout:Layout,n:usize)->usize{
    let mut checksum=0usize;

    for _ in 0..n{
        let ptr=allocator.alloc(layout).unwrap();

        unsafe{
            std::ptr::write_volatile(ptr.as_ptr(),1);
            checksum=checksum.wrapping_add(ptr.as_ptr() as usize);
            allocator.free(ptr,layout.align());
        }
    }

    checksum
}

#[cfg(not(bench_b2))]
fn benchmark<A:Allocator>(name:&str,allocator:&mut A){
    let sizes=[
        8,16,32,64,128,256,512,
        1024,2048,4096,8192,16384,
        32768,65536
    ];

    for size in sizes{
        let layout=Layout::from_size_align(size,8).unwrap();

        let mut checksum=run(allocator,layout,WARMUP);
        let mut times=[0f64;ROUNDS];

        for i in 0..ROUNDS{
            let start=Instant::now();

            checksum=checksum.wrapping_add(
                run(allocator,layout,REPEAT)
            );

            let elapsed=start.elapsed().as_nanos();
            times[i]=elapsed as f64/REPEAT as f64;
        }

        times.sort_by(|a,b|a.partial_cmp(b).unwrap());

        let median=times[ROUNDS/2];
        let mean=times.iter().sum::<f64>()/ROUNDS as f64;
        let min=times[0];
        let max=times[ROUNDS-1];
        let throughput=1000.0/median;

        println!(
            "{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{}",
            name,size,median,mean,min,max,throughput,checksum
        );
    }
}