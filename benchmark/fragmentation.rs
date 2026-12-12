use rlsf::FragmentStats;

const B3_REPEAT:usize=200000;
const SAMPLE_INTERVAL:usize=1000;
const B3_ROUNDS:usize=5;

#[derive(Default)]
struct FragmentResult{
    requested:f64,
    occupied:f64,
    free_total:f64,
    largest_free:f64,
    free_count:f64,
    internal:f64,
    external:f64,
    overhead:f64,
    utilization:f64,
    samples:usize,
}
impl FragmentResult{
    fn sample<A:FragmentStats>(
        &mut self,
        allocator:&A,
        initial_free:usize,
        requested:usize,
        live_count:usize,
        budget:usize
    ){
        let (free_total,largest_free,free_count)=allocator.free_stats();

        let occupied=initial_free.checked_sub(free_total).unwrap();

        let header=live_count*(rlsf::GRANULARITY/2);
        let payload=occupied.checked_sub(header).unwrap();

        assert!(payload>=requested);

        let internal=if payload>0{
            1.0-requested as f64/payload as f64
        }else{
            0.0
        };

        let external=if free_total>0{
            1.0-largest_free as f64/free_total as f64
        }else{
            0.0
        };

        let overhead=if occupied>0{
            1.0-requested as f64/occupied as f64
        }else{
            0.0
        };

        let utilization=requested as f64/budget as f64;

        self.requested+=requested as f64;
        self.occupied+=occupied as f64;
        self.free_total+=free_total as f64;
        self.largest_free+=largest_free as f64;
        self.free_count+=free_count as f64;
        self.internal+=internal;
        self.external+=external;
        self.overhead+=overhead;
        self.utilization+=utilization;
        self.samples+=1;
    }
}
impl FragmentResult{
    fn output(
        &self,
        name:&str,
        workload:&str,
        metadata:usize,
        initial_free:usize,
        failures:usize,
        warmup_failures:usize
    ){
        let n=self.samples as f64;

        assert!(n>0.0);

        println!(
            "{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.4},{:.4},{:.4},{:.4},{},{},{}",
            name,
            workload,
            metadata,
            initial_free,
            self.requested/n,
            self.occupied/n,
            self.free_total/n,
            self.largest_free/n,
            self.free_count/n,
            self.internal/n*100.0,
            self.external/n*100.0,
            self.overhead/n*100.0,
            self.utilization/n*100.0,
            failures,
            warmup_failures,
            self.samples
        );
    }
}
#[derive(Clone,Copy)]
struct Slot{
    ptr:NonNull<u8>,
    size:usize,
}
fn execute<A:Allocator>(
    allocator:&mut A,
    slots:&mut [Option<Slot>],
    op:&Operation,
    requested:&mut usize,
    live_count:&mut usize
)->bool{
    let index=op.index;

    if let Some(slot)=slots[index].take(){
        unsafe{
            allocator.free(slot.ptr,8);
        }

        *requested-=slot.size;
        *live_count-=1;
    }

    if let Some(ptr)=allocator.alloc(op.layout){
        let size=op.layout.size();

        slots[index]=Some(Slot{
            ptr,
            size,
        });

        *requested+=size;
        *live_count+=1;

        true
    }else{
        false
    }
}
fn benchmark<A:Allocator+FragmentStats>(
    name:&str,
    allocator:&mut A
){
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

    let metadata=allocator.metadata_bytes();

    let (initial_free,initial_largest,initial_count)=
        allocator.free_stats();

    let external_metadata=match name{
        "original"|"linear"|"compact"=>metadata,
        "in_pool"=>0,
        _=>mem::size_of_val(allocator),
    };

    let budget=POOL_SIZE+external_metadata;

    assert!(initial_free>0);
    assert_eq!(initial_count,1);
    assert_eq!(initial_free,initial_largest);
    assert_eq!(B3_REPEAT,B2_REPEAT);

    eprintln!(
        "{} metadata: {}, initial_free: {}, budget: {}",
        name,metadata,initial_free,budget
    );

    for workload in workloads{
        let mut result=FragmentResult::default();

        let mut failures=0usize;
        let mut warmup_failures=0usize;

        for round in 0..B3_ROUNDS{
            let seed=SEED+round as u64*10007
                +workload.mode as u64*1000003;

            let (initial,operations)=generate(workload,seed);

            let mut slots=vec![None;workload.count];

            let mut requested=0usize;
            let mut live_count=0usize;

            for i in 0..workload.count{
                let ptr=allocator.alloc(initial[i])
                    .expect("initial allocation failed");

                let size=initial[i].size();

                slots[i]=Some(Slot{
                    ptr,
                    size,
                });

                requested+=size;
                live_count+=1;
            }

            for op in &operations[..B2_WARMUP]{
                let success=execute(
                    allocator,
                    &mut slots,
                    op,
                    &mut requested,
                    &mut live_count
                );

                if !success{
                    warmup_failures+=1;
                }
            }

            for (i,op) in operations[B2_WARMUP..].iter().enumerate(){
                let success=execute(
                    allocator,
                    &mut slots,
                    op,
                    &mut requested,
                    &mut live_count
                );

                if !success{
                    failures+=1;
                }

                if (i+1)%SAMPLE_INTERVAL==0{
                    result.sample(
                        allocator,
                        initial_free,
                        requested,
                        live_count,
                        budget
                    );
                }
            }

            for slot in slots{
                if let Some(slot)=slot{
                    unsafe{
                        allocator.free(slot.ptr,8);
                    }

                    requested-=slot.size;
                    live_count-=1;
                }
            }

            assert_eq!(requested,0);
            assert_eq!(live_count,0);

            let (total,largest,count)=allocator.free_stats();

            assert_eq!(total,initial_free);
            assert_eq!(largest,initial_largest);
            assert_eq!(count,initial_count);
        }

        assert_eq!(
            result.samples,
            B3_ROUNDS*(B3_REPEAT/SAMPLE_INTERVAL)
        );

        result.output(
            name,
            workload.name,
            metadata,
            initial_free,
            failures,
            warmup_failures
        );
    }
}