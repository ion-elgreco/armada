// A stand-in for the Armada server, for the interop test of the generated
// client: grpc-go with Armada's own generated stubs, so the wire behaviour is
// the one the real server has.
package main

import (
	"context"
	"fmt"
	"net"
	"os"

	"github.com/gogo/protobuf/types"
	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/metadata"
	"google.golang.org/grpc/status"

	"github.com/armadaproject/armada/pkg/api"
)

type submit struct {
	api.UnimplementedSubmitServer
}

func (submit) Health(context.Context, *types.Empty) (*api.HealthCheckResponse, error) {
	return &api.HealthCheckResponse{Status: api.HealthCheckResponse_SERVING}, nil
}

// SubmitJobs answers with one item per job, whose id carries what the server
// decoded: the bearer token and the image of the first container (a proto2
// k8s message nested in a proto3 one).
func (submit) SubmitJobs(ctx context.Context, req *api.JobSubmitRequest) (*api.JobSubmitResponse, error) {
	md, _ := metadata.FromIncomingContext(ctx)
	auth := ""
	if v := md.Get("authorization"); len(v) > 0 {
		auth = v[0]
	}
	res := &api.JobSubmitResponse{}
	for i, item := range req.JobRequestItems {
		image := ""
		if len(item.PodSpecs) > 0 && len(item.PodSpecs[0].Containers) > 0 {
			image = item.PodSpecs[0].Containers[0].Image
		}
		res.JobResponseItems = append(res.JobResponseItems, &api.JobSubmitResponseItem{
			JobId: fmt.Sprintf("%s/%s/%d/%s/%s", req.Queue, req.JobSetId, i, image, auth),
		})
	}
	return res, nil
}

func (submit) GetQueue(_ context.Context, req *api.QueueGetRequest) (*api.Queue, error) {
	if req.Name == "missing" {
		return nil, status.Errorf(codes.NotFound, "queue %q does not exist", req.Name)
	}
	return &api.Queue{Name: req.Name, PriorityFactor: 2}, nil
}

type event struct {
	api.UnimplementedEventServer
}

// Only GetQueues: the other calls of the queue service are unimplemented.
type queue struct {
	api.UnimplementedQueueServiceServer
}

// GetQueues streams two queues and the end marker.
func (queue) GetQueues(_ *api.StreamingQueueGetRequest, srv api.QueueService_GetQueuesServer) error {
	for _, name := range []string{"a", "b"} {
		queue := &api.StreamingQueueMessage{Event: &api.StreamingQueueMessage_Queue{Queue: &api.Queue{Name: name}}}
		if err := srv.Send(queue); err != nil {
			return err
		}
	}
	return srv.Send(&api.StreamingQueueMessage{Event: &api.StreamingQueueMessage_End{End: &api.EndMarker{}}})
}

func (event) GetJobSetEvents(req *api.JobSetRequest, srv api.Event_GetJobSetEventsServer) error {
	// The queue "flaky" drops the stream after two events, and goes on from the last one
	// that the client names.
	first, last := 0, 3
	if req.Queue == "flaky" {
		if req.FromMessageId == "" {
			last = 2
		} else {
			fmt.Sscanf(req.FromMessageId, "%d", &first)
			first++
		}
	}
	for i := first; i < last; i++ {
		err := srv.Send(&api.EventStreamMessage{
			Id: fmt.Sprintf("%d", i),
			Message: &api.EventMessage{Events: &api.EventMessage_Submitted{
				Submitted: &api.JobSubmittedEvent{JobId: fmt.Sprintf("job-%d", i), JobSetId: req.Id, Queue: req.Queue},
			}},
		})
		if err != nil {
			return err
		}
	}
	if req.ErrorIfMissing {
		return status.Error(codes.NotFound, "job set does not exist")
	}
	if req.Queue == "flaky" && req.FromMessageId == "" {
		return status.Error(codes.Unavailable, "the stream dropped")
	}
	return nil
}

func main() {
	lis, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	s := grpc.NewServer()
	api.RegisterSubmitServer(s, &submit{})
	api.RegisterEventServer(s, &event{})
	api.RegisterQueueServiceServer(s, &queue{})
	fmt.Println(lis.Addr().String())
	os.Stdout.Sync()
	if err := s.Serve(lis); err != nil {
		panic(err)
	}
}
