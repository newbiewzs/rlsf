const B2_REPEAT:usize=200000;
const B2_WARMUP:usize=20000;
const B2_ROUNDS:usize=15;
const SEED:u64=20261211;

#[derive(Clone,Copy)]
struct Operation{
    index:usize,
    layout:Layout,
}

#[derive(Clone,Copy)]
struct Workload{
    name:&'static str,
    count:usize,
    mode:usize,
}

struct Rng{
    state:u64,
}

impl Rng{
    fn new(seed:u64)->Self{
        Self{state:seed}
    }

    #[inline]
    fn next(&mut self)->u64{
        let mut x=self.state;

        x^=x<<13;
        x^=x>>7;
        x^=x<<17;

        self.state=x;
        x
    }

    #[inline]
    fn range(&mut self,l:usize,r:usize)->usize{
        l+(self.next() as usize)%(r-l+1)
    }
}

fn gen_size(rng:&mut Rng,mode:usize)->usize{
    match mode{
        0=>rng.range(8,512),

        1=>rng.range(512,4096),

        2=>{
            let p=rng.range(0,99);

            if p<70{
                rng.range(8,256)
            }else if p<90{
                rng.range(257,2048)
            }else if p<98{
                rng.range(2049,16384)
            }else{
                rng.range(16385,65536)
            }
        }

        3=>{
            let p=rng.range(0,99);

            if p<60{
                rng.range(16,256)
            }else{
                rng.range(4096,16384)
            }
        }

        _=>unreachable!(),
    }
}

fn generate(
    workload:Workload,
    seed:u64
)->(Vec<Layout>,Vec<Operation>){
    let mut rng=Rng::new(seed);

    let mut initial=Vec::with_capacity(workload.count);
    let mut operations=Vec::with_capacity(B2_REPEAT+B2_WARMUP);

    for _ in 0..workload.count{
        let size=gen_size(&mut rng,workload.mode);
        let layout=Layout::from_size_align(size,8).unwrap();

        initial.push(layout);
    }

    for _ in 0..B2_REPEAT+B2_WARMUP{
        let index=rng.range(0,workload.count-1);
        let size=gen_size(&mut rng,workload.mode);
        let layout=Layout::from_size_align(size,8).unwrap();

        operations.push(Operation{index,layout});
    }

    (initial,operations)
}

#[inline(never)]
fn run_mixed<A:Allocator>(
    allocator:&mut A,
    slots:&mut [Option<NonNull<u8>>],
    operations:&[Operation]
)->(usize,usize){
    let mut checksum=0usize;
    let mut failures=0usize;

    for op in operations{
        let index=op.index;

        if let Some(ptr)=slots[index].take(){
            unsafe{
                allocator.free(ptr,8);
            }
        }

        if let Some(ptr)=allocator.alloc(op.layout){
            unsafe{
                std::ptr::write_volatile(ptr.as_ptr(),1);
            }

            checksum=checksum.wrapping_add(ptr.as_ptr() as usize);
            slots[index]=Some(ptr);
        }else{
            failures+=1;
        }
    }

    (checksum,failures)
}

fn benchmark<A:Allocator>(name:&str,allocator:&mut A){
    let workloads=[
        Workload{
            name:"small",
            count:4096,
            mode:0,
        },
        Workload{
            name:"medium",
            count:2048,
            mode:1,
        },
        Workload{
            name:"mixed",
            count:1024,
            mode:2,
        },
        Workload{
            name:"fragmented",
            count:1024,
            mode:3,
        },
    ];

    for workload in workloads{
        let mut times=[0f64;B2_ROUNDS];
        let mut checksum=0usize;
        let mut failures=0usize;
        let mut warmup_failures=0usize;

        for round in 0..B2_ROUNDS{
            let seed=SEED+round as u64*10007
                +workload.mode as u64*1000003;

            let (initial,operations)=generate(workload,seed);

            let mut slots=vec![None;workload.count];

            for i in 0..workload.count{
                let ptr=allocator.alloc(initial[i]).expect(
                    "initial allocation failed"
                );

                unsafe{
                    std::ptr::write_volatile(ptr.as_ptr(),1);
                }

                slots[i]=Some(ptr);
            }

            let (warm_checksum,warm_failed)=run_mixed(
                allocator,
                &mut slots,
                &operations[..B2_WARMUP]
            );

            checksum=checksum.wrapping_add(warm_checksum);
            warmup_failures+=warm_failed;

            let start=Instant::now();

            let (value,failed)=run_mixed(
                allocator,
                &mut slots,
                &operations[B2_WARMUP..]
            );

            let elapsed=start.elapsed().as_nanos();

            times[round]=elapsed as f64/B2_REPEAT as f64;

            checksum=checksum.wrapping_add(value);
            failures+=failed;

            for slot in slots{
                if let Some(ptr)=slot{
                    unsafe{
                        allocator.free(ptr,8);
                    }
                }
            }
        }

        times.sort_by(|a,b|a.partial_cmp(b).unwrap());

        let median=times[B2_ROUNDS/2];
        let mean=times.iter().sum::<f64>()/B2_ROUNDS as f64;
        let min=times[0];
        let max=times[B2_ROUNDS-1];
        let throughput=1000.0/median;

        let variance=times.iter()
            .map(|x|(x-mean)*(x-mean))
            .sum::<f64>()/B2_ROUNDS as f64;

        let stddev=variance.sqrt();

        println!(
            "{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{}",
            name,
            workload.name,
            workload.count,
            median,
            mean,
            min,
            max,
            stddev,
            throughput,
            failures,
            warmup_failures,
            checksum
        );
    }
}